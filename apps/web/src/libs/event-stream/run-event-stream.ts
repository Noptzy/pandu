import { EventStreamError, errorKindForStatus, toEventStreamError } from "./event-stream-errors.ts"
import { createSseParser, type SseFrame } from "./sse-parser.ts"

export interface EventStreamRequest {
	url: string
	method?: "GET" | "POST"
	body?: unknown
	headers?: Record<string, string>
}

export type EventStreamOutcome =
	{ status: "done" } | { status: "aborted" } | { status: "error"; message: string }

export interface RunEventStreamOptions<TEvent> {
	request: EventStreamRequest
	signal: AbortSignal
	parse: (name: string, data: unknown) => TEvent | null
	onEvent: (event: TEvent) => void
	onOpen?: () => void
}

async function openStream(
	request: EventStreamRequest,
	signal: AbortSignal,
): Promise<ReadableStream<Uint8Array>> {
	const hasBody = request.body !== undefined
	const headers: Record<string, string> = { Accept: "text/event-stream", ...request.headers }
	if (hasBody) headers["Content-Type"] = "application/json"
	let response: Response
	try {
		response = await fetch(request.url, {
			method: request.method ?? (hasBody ? "POST" : "GET"),
			headers,
			body: hasBody ? JSON.stringify(request.body) : undefined,
			credentials: "include",
			cache: "no-store",
			signal,
		})
	} catch {
		throw new EventStreamError("network")
	}
	if (!response.ok) {
		await response.body?.cancel().catch(() => undefined)
		throw new EventStreamError(errorKindForStatus(response.status))
	}
	if (!response.body) throw new EventStreamError("network")
	return response.body
}

async function readChunk(reader: ReadableStreamDefaultReader<Uint8Array>) {
	try {
		return await reader.read()
	} catch {
		throw new EventStreamError("network")
	}
}

function deliver<TEvent>(
	frame: SseFrame,
	parse: RunEventStreamOptions<TEvent>["parse"],
	onEvent: (event: TEvent) => void,
) {
	let event: TEvent | null
	try {
		event = parse(frame.event, JSON.parse(frame.data))
	} catch {
		throw new EventStreamError("malformed")
	}
	if (event !== null) onEvent(event)
}

async function readFrames(
	body: ReadableStream<Uint8Array>,
	signal: AbortSignal,
	onFrame: (frame: SseFrame) => void,
) {
	const reader = body.getReader()
	const decoder = new TextDecoder()
	const parser = createSseParser((frame) => {
		if (!signal.aborted) onFrame(frame)
	})
	try {
		for (let chunk = await readChunk(reader); !chunk.done; chunk = await readChunk(reader)) {
			parser.push(decoder.decode(chunk.value, { stream: true }))
		}
		parser.push(decoder.decode())
		if (parser.finish() && !signal.aborted) throw new EventStreamError("network")
	} finally {
		reader.cancel().catch(() => undefined)
	}
}

export async function runEventStream<TEvent>(
	options: RunEventStreamOptions<TEvent>,
): Promise<EventStreamOutcome> {
	const { request, signal, parse, onEvent, onOpen } = options
	try {
		const body = await openStream(request, signal)
		if (signal.aborted) return { status: "aborted" }
		onOpen?.()
		await readFrames(body, signal, (frame) => deliver(frame, parse, onEvent))
		return signal.aborted ? { status: "aborted" } : { status: "done" }
	} catch (error) {
		if (signal.aborted) return { status: "aborted" }
		return { status: "error", message: toEventStreamError(error).message }
	}
}

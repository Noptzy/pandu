import { vi } from "vitest"

const encoder = new TextEncoder()

export type Chunk = string | Uint8Array

function toBytes(chunk: Chunk): Uint8Array {
	return typeof chunk === "string" ? encoder.encode(chunk) : chunk
}

function abortError() {
	return new DOMException("The operation was aborted", "AbortError")
}

export function streamOf(chunks: readonly Chunk[], failWith?: Error): ReadableStream<Uint8Array> {
	let index = 0
	return new ReadableStream<Uint8Array>({
		pull(controller) {
			const next = chunks[index]
			if (next !== undefined) {
				index += 1
				controller.enqueue(toBytes(next))
				return
			}
			if (failWith) controller.error(failWith)
			else controller.close()
		},
	})
}

export function sseResponse(chunks: readonly Chunk[], failWith?: Error): Response {
	return new Response(streamOf(chunks, failWith), {
		status: 200,
		headers: { "content-type": "text/event-stream" },
	})
}

export function controlledStream(signal: AbortSignal) {
	let handle: ReadableStreamDefaultController<Uint8Array> | undefined
	const body = new ReadableStream<Uint8Array>({
		start(controller) {
			handle = controller
		},
	})
	signal.addEventListener("abort", () => handle?.error(abortError()))
	return {
		response: new Response(body, { status: 200 }),
		push: (chunk: Chunk) => handle?.enqueue(toBytes(chunk)),
		close: () => handle?.close(),
		fail: (error: Error) => handle?.error(error),
	}
}

export function stubFetch(respond: (init: RequestInit) => Response | Promise<Response>) {
	const fetchMock = vi.fn(
		(_url: string, init: RequestInit) =>
			new Promise<Response>((resolve, reject) => {
				const signal = init.signal as AbortSignal
				if (signal.aborted) {
					reject(abortError())
					return
				}
				signal.addEventListener("abort", () => reject(abortError()))
				Promise.resolve(respond(init)).then(resolve, reject)
			}),
	)
	vi.stubGlobal("fetch", fetchMock)
	return fetchMock
}

export async function nextTick() {
	await new Promise((resolve) => setTimeout(resolve, 0))
}

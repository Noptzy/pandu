import { afterEach, describe, expect, it, vi } from "vitest"
import { EVENT_STREAM_MESSAGES } from "../event-stream-errors.ts"
import { nextTick, sseResponse, stubFetch } from "./fake-sse.ts"
import { run } from "./run-helpers.ts"

afterEach(() => vi.unstubAllGlobals())

describe("failures", () => {
	it("reports malformed JSON in plain language and stops delivering", async () => {
		stubFetch(() => sseResponse(['data: {"ok":1}\n\n', "data: {oops\n\n", 'data: {"late":1}\n\n']))
		const { outcome, events } = run()
		expect(await outcome).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.malformed })
		expect(events).toEqual([{ name: "message", value: { ok: 1 } }])
	})

	it("treats a parser that throws as malformed", async () => {
		stubFetch(() => sseResponse(["data: 1\n\n"]))
		const parse = () => {
			throw new Error("zod: invalid_type at path text")
		}
		expect(await run({ parse }).outcome).toEqual({
			status: "error",
			message: EVENT_STREAM_MESSAGES.malformed,
		})
	})

	it("reports a dropped connection when the stream is cut in the middle of a frame", async () => {
		stubFetch(() => sseResponse(['data: {"a":1}\n\n', 'data: {"b":']))
		const { outcome, events } = run()
		expect(await outcome).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.network })
		expect(events).toEqual([{ name: "message", value: { a: 1 } }])
	})

	it("reports a dropped connection when the last frame has no blank line", async () => {
		stubFetch(() => sseResponse(["event: done\ndata: {}\n"]))
		expect(await run().outcome).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.network })
	})

	it("reports a dropped connection when the reader fails", async () => {
		stubFetch(() => sseResponse(["data: 1\n\n"], new TypeError("terminated: other side closed")))
		const { outcome, events } = run()
		const result = await outcome
		expect(result).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.network })
		expect(events).toHaveLength(1)
	})

	it("reports a dropped connection when fetch rejects without leaking its text", async () => {
		stubFetch(() => Promise.reject(new TypeError("Failed to fetch https://internal.example")))
		const result = await run().outcome
		expect(result).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.network })
		expect(JSON.stringify(result)).not.toContain("internal")
	})

	it("reports a dropped connection when the response has no body", async () => {
		stubFetch(() => new Response(null, { status: 200 }))
		expect(await run().outcome).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES.network })
	})

	it.each([
		[401, "auth"],
		[403, "auth"],
		[429, "busy"],
		[500, "server"],
		[502, "server"],
		[404, "request"],
	] as const)(
		"maps status %i to a plain message and hides the server text",
		async (status, kind) => {
			stubFetch(() => new Response("pq: connection refused at 10.0.0.5", { status }))
			const onOpen = vi.fn()
			const result = await run({ onOpen }).outcome
			expect(result).toEqual({ status: "error", message: EVENT_STREAM_MESSAGES[kind] })
			expect(onOpen).not.toHaveBeenCalled()
		},
	)

	it("reports an unknown problem when the event callback throws", async () => {
		stubFetch(() => sseResponse(["data: 1\n\n"]))
		const onEvent = () => {
			throw new Error("render exploded")
		}
		expect(await run({ onEvent }).outcome).toEqual({
			status: "error",
			message: EVENT_STREAM_MESSAGES.unknown,
		})
	})

	it("does not retry by itself", async () => {
		const fetchMock = stubFetch(() => new Response("", { status: 503 }))
		await run().outcome
		await nextTick()
		expect(fetchMock).toHaveBeenCalledTimes(1)
	})
})

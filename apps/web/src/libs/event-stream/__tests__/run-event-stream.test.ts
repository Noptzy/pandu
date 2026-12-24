import { afterEach, describe, expect, it, vi } from "vitest"
import { controlledStream, nextTick, sseResponse, stubFetch } from "./fake-sse.ts"
import { run } from "./run-helpers.ts"

afterEach(() => vi.unstubAllGlobals())

describe("request", () => {
	it("posts the body as JSON with the session cookie", async () => {
		const fetchMock = stubFetch(() => sseResponse([]))
		await run().outcome
		const [url, init] = fetchMock.mock.calls[0] ?? []
		expect(url).toBe("/api/v1/assistant/stream")
		expect(init).toMatchObject({
			method: "POST",
			body: '{"q":"halo"}',
			credentials: "include",
			cache: "no-store",
			headers: { Accept: "text/event-stream", "Content-Type": "application/json" },
		})
	})

	it("uses GET without a body or content type", async () => {
		const fetchMock = stubFetch(() => sseResponse([]))
		await run({ request: { url: "/api/v1/events" } }).outcome
		const init = fetchMock.mock.calls[0]?.[1]
		expect(init?.method).toBe("GET")
		expect(init?.body).toBeUndefined()
		expect(init?.headers).toEqual({ Accept: "text/event-stream" })
	})

	it("merges extra headers and honors an explicit method", async () => {
		const fetchMock = stubFetch(() => sseResponse([]))
		await run({ request: { url: "/x", method: "GET", headers: { "X-Csrf": "t" } } }).outcome
		expect(fetchMock.mock.calls[0]?.[1]?.headers).toEqual({
			Accept: "text/event-stream",
			"X-Csrf": "t",
		})
	})
})

describe("events", () => {
	it("delivers typed events in order and reports done", async () => {
		stubFetch(() => sseResponse(['event: token\ndata: {"t":"a"}\n\n', "event: done\ndata: {}\n\n"]))
		const onOpen = vi.fn()
		const { outcome, events } = run({ onOpen })
		expect(await outcome).toEqual({ status: "done" })
		expect(events).toEqual([
			{ name: "token", value: { t: "a" } },
			{ name: "done", value: {} },
		])
		expect(onOpen).toHaveBeenCalledTimes(1)
	})

	it("reassembles frames split across chunks, including a split multi-byte character", async () => {
		const bytes = new TextEncoder().encode('event: token\ndata: {"t":"kopi é ☕"}\n\n')
		const cut = bytes.indexOf(0xc3) + 1
		stubFetch(() =>
			sseResponse([bytes.slice(0, cut), bytes.slice(cut, cut + 9), bytes.slice(cut + 9)]),
		)
		const { outcome, events } = run()
		expect(await outcome).toEqual({ status: "done" })
		expect(events).toEqual([{ name: "token", value: { t: "kopi é ☕" } }])
	})

	it("joins multi-line data before parsing", async () => {
		stubFetch(() => sseResponse(['event: plan\ndata: {"a":\ndata: 1}\n\n']))
		const { events } = run()
		await nextTick()
		expect(events).toEqual([{ name: "plan", value: { a: 1 } }])
	})

	it("skips comments and events the parser declines", async () => {
		stubFetch(() => sseResponse([": ping\n\nevent: noise\ndata: 1\n\nevent: token\ndata: 2\n\n"]))
		const { outcome, events } = run({
			parse: (name, value) => (name === "noise" ? null : { name, value }),
		})
		expect(await outcome).toEqual({ status: "done" })
		expect(events).toEqual([{ name: "token", value: 2 }])
	})

	it("finishes without events on an empty stream", async () => {
		stubFetch(() => sseResponse([]))
		const { outcome, events } = run()
		expect(await outcome).toEqual({ status: "done" })
		expect(events).toEqual([])
	})
})

describe("abort", () => {
	it("reports aborted when the signal fires before the response arrives", async () => {
		stubFetch(() => new Promise<Response>(() => undefined))
		const controller = new AbortController()
		const { outcome } = run({ signal: controller.signal })
		controller.abort()
		expect(await outcome).toEqual({ status: "aborted" })
	})

	it("reports aborted when the signal is already aborted", async () => {
		const fetchMock = stubFetch(() => sseResponse(["data: 1\n\n"]))
		const controller = new AbortController()
		controller.abort()
		const { outcome, events } = run({ signal: controller.signal })
		expect(await outcome).toEqual({ status: "aborted" })
		expect(events).toEqual([])
		expect(fetchMock).toHaveBeenCalledTimes(1)
	})

	it("stops delivering and reports aborted when the signal fires mid-stream", async () => {
		const controller = new AbortController()
		let live: ReturnType<typeof controlledStream> | undefined
		stubFetch((init) => {
			live = controlledStream(init.signal as AbortSignal)
			return live.response
		})
		const { outcome, events } = run({ signal: controller.signal })
		await nextTick()
		live?.push('data: {"n":1}\n\n')
		await nextTick()
		expect(events).toHaveLength(1)
		controller.abort()
		expect(await outcome).toEqual({ status: "aborted" })
		expect(events).toHaveLength(1)
	})

	it("drops the rest of a chunk once an event handler aborts", async () => {
		stubFetch(() => sseResponse(["data: 1\n\ndata: 2\n\ndata: 3\n\n"]))
		const controller = new AbortController()
		const seen: unknown[] = []
		const outcome = await run({
			signal: controller.signal,
			onEvent: (event) => {
				seen.push(event.value)
				controller.abort()
			},
		}).outcome
		expect(outcome).toEqual({ status: "aborted" })
		expect(seen).toEqual([1])
	})
})

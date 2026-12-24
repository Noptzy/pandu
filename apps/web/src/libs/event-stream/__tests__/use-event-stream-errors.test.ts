import { act } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { EVENT_STREAM_MESSAGES } from "../event-stream-errors.ts"
import { nextTick, sseResponse, stubFetch } from "./fake-sse.ts"
import { mount, REQUEST } from "./stream-helpers.ts"

afterEach(() => vi.unstubAllGlobals())

describe("useEventStream errors", () => {
	it("shows a plain Indonesian error when the connection drops", async () => {
		stubFetch(() => sseResponse(["data: 1\n\n"], new TypeError("terminated")))
		const { result } = mount()
		await act(async () => {
			await result.current.start(REQUEST)
		})
		expect(result.current.status).toBe("error")
		expect(result.current.error).toBe(EVENT_STREAM_MESSAGES.network)
	})

	it("shows a plain Indonesian error for a malformed event", async () => {
		stubFetch(() => sseResponse(["data: {broken\n\n"]))
		const { result } = mount()
		await act(async () => {
			await result.current.start(REQUEST)
		})
		expect(result.current.status).toBe("error")
		expect(result.current.error).toBe(EVENT_STREAM_MESSAGES.malformed)
	})

	it("never exposes the server text of a failed request", async () => {
		stubFetch(() => new Response("panic: nil pointer dereference", { status: 500 }))
		const { result } = mount()
		await act(async () => {
			await result.current.start(REQUEST)
		})
		expect(result.current.error).toBe(EVENT_STREAM_MESSAGES.server)
		expect(result.current.error).not.toContain("panic")
	})

	it("does not retry after an error", async () => {
		const fetchMock = stubFetch(() => new Response("", { status: 503 }))
		const { result } = mount()
		await act(async () => {
			await result.current.start(REQUEST)
			await nextTick()
		})
		expect(fetchMock).toHaveBeenCalledTimes(1)
	})

	it("clears an earlier error when a new request starts", async () => {
		stubFetch(() => new Response("", { status: 500 }))
		const { result } = mount()
		await act(async () => {
			await result.current.start(REQUEST)
		})
		expect(result.current.status).toBe("error")
		stubFetch(() => sseResponse([]))
		await act(async () => {
			await result.current.start(REQUEST)
		})
		expect(result.current.status).toBe("done")
		expect(result.current.error).toBeNull()
	})
})

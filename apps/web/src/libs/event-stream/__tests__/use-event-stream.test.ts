import { act } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { controlledStream, nextTick, stubFetch } from "./fake-sse.ts"
import { mount, REQUEST, type Token } from "./stream-helpers.ts"

afterEach(() => vi.unstubAllGlobals())

describe("useEventStream", () => {
	it("starts idle with no error", () => {
		const { result } = mount()
		expect(result.current.status).toBe("idle")
		expect(result.current.error).toBeNull()
	})

	it("goes from connecting to streaming to done and returns the outcome", async () => {
		const events: Token[] = []
		let live: ReturnType<typeof controlledStream> | undefined
		stubFetch((init) => {
			live = controlledStream(init.signal as AbortSignal)
			return live.response
		})
		const { result } = mount((event) => events.push(event))
		let pending: ReturnType<typeof result.current.start> | undefined
		act(() => {
			pending = result.current.start(REQUEST)
		})
		expect(result.current.status).toBe("connecting")
		await act(async () => {
			await nextTick()
		})
		expect(result.current.status).toBe("streaming")
		await act(async () => {
			live?.push('event: token\ndata: {"t":"a"}\n\n')
			live?.close()
			await pending
		})
		expect(result.current.status).toBe("done")
		expect(result.current.error).toBeNull()
		expect(events).toEqual([{ name: "token", value: { t: "a" } }])
		expect(await pending).toEqual({ status: "done" })
	})

	it("calls the latest event callback, not the one from the first render", async () => {
		const first = vi.fn()
		const second = vi.fn()
		let live: ReturnType<typeof controlledStream> | undefined
		stubFetch((init) => {
			live = controlledStream(init.signal as AbortSignal)
			return live.response
		})
		const { result, rerender } = mount(first)
		act(() => {
			void result.current.start(REQUEST)
		})
		await act(async () => {
			await nextTick()
		})
		rerender({ onEvent: second })
		await act(async () => {
			live?.push("data: 1\n\n")
			await nextTick()
		})
		expect(first).not.toHaveBeenCalled()
		expect(second).toHaveBeenCalledTimes(1)
		await act(async () => {
			result.current.abort()
		})
	})

	it("returns to idle without an error when aborted", async () => {
		const onEvent = vi.fn()
		let live: ReturnType<typeof controlledStream> | undefined
		let signal: AbortSignal | undefined
		stubFetch((init) => {
			signal = init.signal as AbortSignal
			live = controlledStream(signal)
			return live.response
		})
		const { result } = mount(onEvent)
		let pending: ReturnType<typeof result.current.start> | undefined
		act(() => {
			pending = result.current.start(REQUEST)
		})
		await act(async () => {
			await nextTick()
		})
		act(() => result.current.abort())
		expect(signal?.aborted).toBe(true)
		expect(result.current.status).toBe("idle")
		await act(async () => {
			await pending
		})
		expect(await pending).toEqual({ status: "aborted" })
		expect(result.current.status).toBe("idle")
		expect(result.current.error).toBeNull()
		expect(onEvent).not.toHaveBeenCalled()
	})

	it("can abort when nothing is running", () => {
		const { result } = mount()
		expect(() => act(() => result.current.abort())).not.toThrow()
		expect(result.current.status).toBe("idle")
	})

	it("aborts the previous stream when a new one starts and keeps the new state", async () => {
		const signals: AbortSignal[] = []
		let second: ReturnType<typeof controlledStream> | undefined
		stubFetch((init) => {
			const signal = init.signal as AbortSignal
			signals.push(signal)
			const live = controlledStream(signal)
			if (signals.length === 2) second = live
			return live.response
		})
		const { result } = mount()
		let first: ReturnType<typeof result.current.start> | undefined
		let next: ReturnType<typeof result.current.start> | undefined
		act(() => {
			first = result.current.start(REQUEST)
		})
		await act(async () => {
			await nextTick()
		})
		act(() => {
			next = result.current.start(REQUEST)
		})
		await act(async () => {
			await nextTick()
		})
		expect(signals[0]?.aborted).toBe(true)
		expect(await first).toEqual({ status: "aborted" })
		expect(result.current.status).toBe("streaming")
		await act(async () => {
			second?.close()
			await next
		})
		expect(result.current.status).toBe("done")
	})

	it("aborts the open stream on unmount", async () => {
		let signal: AbortSignal | undefined
		stubFetch((init) => {
			signal = init.signal as AbortSignal
			return controlledStream(signal).response
		})
		const { result, unmount } = mount()
		act(() => {
			void result.current.start(REQUEST)
		})
		await act(async () => {
			await nextTick()
		})
		unmount()
		expect(signal?.aborted).toBe(true)
	})
})

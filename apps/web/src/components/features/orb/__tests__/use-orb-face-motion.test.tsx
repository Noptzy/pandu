import { act, render } from "@testing-library/react"
import { describe, expect, it, vi } from "vitest"
import { BASE, gazeOf, harness, installFaceHarness, Probe } from "./face-harness.tsx"

installFaceHarness()

describe("state animations", () => {
	it("bounces the body when done", () => {
		const { getByTestId } = render(<Probe {...BASE} state="done" />)
		const calls = harness.animation.animate.mock.calls as unknown as [
			unknown[],
			KeyframeAnimationOptions,
		][]
		expect(calls.some(([, options]) => options.duration === 850)).toBe(true)
		expect(getByTestId("body")).toBeInTheDocument()
	})

	it("shakes the body on error", () => {
		render(<Probe {...BASE} state="error" />)
		const calls = harness.animation.animate.mock.calls as unknown as [
			unknown[],
			KeyframeAnimationOptions,
		][]
		expect(calls.some(([, options]) => options.duration === 1050)).toBe(true)
	})

	it("plays nothing for calm states", () => {
		render(<Probe {...BASE} state="listening" />)
		expect(harness.animation.animate).not.toHaveBeenCalled()
	})

	it("plays once per state change and not again on a plain rerender", () => {
		const { rerender } = render(<Probe {...BASE} state="done" />)
		const before = harness.animation.animate.mock.calls.length
		rerender(<Probe {...BASE} state="done" />)
		expect(harness.animation.animate.mock.calls.length).toBe(before)
	})
})

describe("reduced motion", () => {
	it("runs no loop, no timer, no pointer listener and no animation", () => {
		const add = vi.spyOn(window, "addEventListener")
		const { container } = render(<Probe {...BASE} state="done" reducedMotion />)
		expect(harness.frames.pending()).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
		expect(add).not.toHaveBeenCalledWith("pointermove", expect.anything())
		act(() => vi.advanceTimersByTime(20000))
		expect(harness.animation.animate).not.toHaveBeenCalled()
		expect(gazeOf(container)).toBeNull()
	})

	it("does not glance while thinking", () => {
		render(<Probe {...BASE} state="thinking" reducedMotion />)
		expect(vi.getTimerCount()).toBe(0)
	})
})

describe("hidden tab", () => {
	it("pauses the loop and the timers and resumes them when shown", () => {
		const { rerender } = render(<Probe {...BASE} state="thinking" tabVisible={false} />)
		expect(harness.frames.pending()).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
		rerender(<Probe {...BASE} state="thinking" tabVisible />)
		expect(harness.frames.pending()).toBe(1)
		expect(vi.getTimerCount()).toBeGreaterThan(0)
	})

	it("does not bounce again when the tab comes back", () => {
		const { rerender } = render(<Probe {...BASE} state="done" />)
		const before = harness.animation.animate.mock.calls.length
		rerender(<Probe {...BASE} state="done" tabVisible={false} />)
		rerender(<Probe {...BASE} state="done" tabVisible />)
		const bounces = harness.animation.animate.mock.calls.filter(
			([, options]) => (options as KeyframeAnimationOptions).duration === 850,
		)
		expect(bounces).toHaveLength(1)
		expect(harness.animation.animate.mock.calls.length).toBeGreaterThanOrEqual(before)
	})
})

describe("cleanup", () => {
	it("removes every timer, frame and listener on unmount", () => {
		const remove = vi.spyOn(window, "removeEventListener")
		const { unmount } = render(<Probe {...BASE} state="thinking" />)
		const { unmount: unmountIdle } = render(<Probe {...BASE} />)
		unmountIdle()
		unmount()
		expect(harness.frames.pending()).toBe(0)
		expect(vi.getTimerCount()).toBe(0)
		expect(remove).toHaveBeenCalledWith("pointermove", expect.any(Function))
	})

	it("works in a browser without Web Animations", () => {
		harness.animation.restore()
		render(<Probe {...BASE} state="done" />)
		expect(() => act(() => vi.advanceTimersByTime(10000))).not.toThrow()
	})
})

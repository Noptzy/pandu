import { act, render } from "@testing-library/react"
import { describe, expect, it, vi } from "vitest"
import {
	BASE,
	gazeOf,
	harness,
	installFaceHarness,
	lookAt,
	Probe,
	settle,
} from "./face-harness.tsx"

installFaceHarness()

describe("gaze", () => {
	it("eases the eyes toward the pointer", () => {
		const { container } = render(<Probe {...BASE} />)
		lookAt(220, 0)
		act(() => harness.frames.flush(1))
		expect(gazeOf(container)).toBe("translate(0.99 0.00)")
		settle()
		expect(gazeOf(container)).toBe("translate(5.50 0.00)")
	})

	it("ignores the pointer when gaze is off", () => {
		const { container } = render(<Probe {...BASE} gaze={false} />)
		lookAt(220, 0)
		settle(3)
		expect(gazeOf(container)).toBe("translate(0.00 0.00)")
	})

	it("recenters the eyes when the state changes", () => {
		const { container, rerender } = render(<Probe {...BASE} />)
		lookAt(220, 0)
		settle()
		rerender(<Probe {...BASE} state="done" />)
		settle()
		expect(gazeOf(container)).toBe("translate(0.00 0.00)")
	})

	it("ignores the pointer and keeps its place after an error", () => {
		const { container, rerender } = render(<Probe {...BASE} />)
		lookAt(220, 0)
		settle()
		rerender(<Probe {...BASE} state="error" />)
		lookAt(-220, 0)
		settle()
		expect(gazeOf(container)).toBe("translate(5.50 0.00)")
	})
})

describe("thinking", () => {
	it("glances around on a timer and ignores the pointer", () => {
		const { container } = render(<Probe {...BASE} state="thinking" />)
		lookAt(220, 220)
		settle()
		expect(gazeOf(container)).toBe("translate(-5.50 -5.50)")
		act(() => vi.advanceTimersByTime(700))
		settle()
		expect(gazeOf(container)).toBe("translate(5.50 -5.50)")
	})

	it("stops glancing as soon as the state changes", () => {
		const { rerender } = render(<Probe {...BASE} state="thinking" />)
		expect(vi.getTimerCount()).toBeGreaterThan(0)
		rerender(<Probe {...BASE} state="idle" />)
		const remaining = vi.getTimerCount()
		act(() => vi.advanceTimersByTime(5000))
		expect(vi.getTimerCount()).toBe(remaining)
	})
})

describe("blinking", () => {
	it("blinks both lids after the first delay and keeps blinking", () => {
		render(<Probe {...BASE} />)
		act(() => vi.advanceTimersByTime(3199))
		expect(harness.animation.animate).not.toHaveBeenCalled()
		act(() => vi.advanceTimersByTime(1))
		expect(harness.animation.animate).toHaveBeenCalledTimes(2)
		act(() => vi.advanceTimersByTime(3200))
		expect(harness.animation.animate).toHaveBeenCalledTimes(4)
	})

	it("does not blink while showing an error", () => {
		render(<Probe {...BASE} state="error" />)
		const before = harness.animation.animate.mock.calls.length
		act(() => vi.advanceTimersByTime(20000))
		const blinks = harness.animation.animate.mock.calls.filter(
			([keyframes]) => (keyframes as unknown[]).length === 3,
		)
		expect(blinks).toHaveLength(0)
		expect(harness.animation.animate.mock.calls.length).toBe(before)
	})

	it("blinks again once the error is gone", () => {
		const { rerender } = render(<Probe {...BASE} state="error" />)
		rerender(<Probe {...BASE} state="idle" />)
		const before = harness.animation.animate.mock.calls.length
		act(() => vi.advanceTimersByTime(3200))
		expect(harness.animation.animate.mock.calls.length).toBe(before + 2)
	})
})

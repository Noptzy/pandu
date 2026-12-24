import { afterEach, describe, expect, it, vi } from "vitest"
import {
	applyGaze,
	isDoubleBlink,
	nextBlinkDelay,
	playBlink,
	playLanding,
	playShake,
} from "../orb-motion.ts"

function animatable() {
	const finished: { onfinish: (() => void) | null } = { onfinish: null }
	const element = document.createElement("span")
	const animate = vi.fn((_keyframes: unknown[], _options: KeyframeAnimationOptions) => finished)
	Object.defineProperty(element, "animate", { configurable: true, value: animate })
	return { element, animate, finished }
}

afterEach(() => vi.restoreAllMocks())

describe("blink timing", () => {
	it("waits between 3.2 and 5.8 seconds", () => {
		expect(nextBlinkDelay(0)).toBe(3200)
		expect(nextBlinkDelay(1)).toBe(5800)
	})

	it("doubles roughly one blink in four", () => {
		expect(isDoubleBlink(0)).toBe(true)
		expect(isDoubleBlink(0.2499)).toBe(true)
		expect(isDoubleBlink(0.25)).toBe(false)
		expect(isDoubleBlink(0.99)).toBe(false)
	})
})

describe("playBlink", () => {
	it("closes every lid once for a single blink", () => {
		const left = animatable()
		const right = animatable()
		playBlink([left.element, right.element], false)
		expect(left.animate).toHaveBeenCalledTimes(1)
		expect(right.animate).toHaveBeenCalledTimes(1)
		expect(left.animate).toHaveBeenCalledWith(
			[
				{ transform: "scaleY(1)" },
				{ transform: "scaleY(.08)", offset: 0.3 },
				{ transform: "scaleY(1)" },
			],
			{ duration: 230, easing: "cubic-bezier(.23,1,.32,1)" },
		)
	})

	it("blinks again after the first blink finishes when doubled", () => {
		const lid = animatable()
		playBlink([lid.element], true)
		expect(lid.animate).toHaveBeenCalledTimes(1)
		lid.finished.onfinish?.()
		expect(lid.animate).toHaveBeenCalledTimes(2)
		expect(lid.animate.mock.calls[1]?.[1]).toEqual({ duration: 230 })
	})

	it("does nothing and does not throw when the browser cannot animate", () => {
		const lid = document.createElement("span")
		expect(() => playBlink([lid], true)).not.toThrow()
	})

	it("accepts an empty list of lids", () => {
		expect(() => playBlink([], false)).not.toThrow()
	})
})

describe("playLanding and playShake", () => {
	it("bounces the body for 850 milliseconds", () => {
		const body = animatable()
		playLanding(body.element)
		const [keyframes, options] = body.animate.mock.calls[0] as unknown as [unknown[], unknown]
		expect(keyframes).toHaveLength(5)
		expect(options).toEqual({ duration: 850, easing: "cubic-bezier(.23,1,.32,1)" })
	})

	it("shakes the body for 1050 milliseconds", () => {
		const body = animatable()
		playShake(body.element)
		const [keyframes, options] = body.animate.mock.calls[0] as unknown as [unknown[], unknown]
		expect(keyframes).toHaveLength(5)
		expect(options).toEqual({ duration: 1050 })
	})

	it("ignore elements without animation support", () => {
		const body = document.createElement("span")
		expect(() => playLanding(body)).not.toThrow()
		expect(() => playShake(body)).not.toThrow()
	})
})

describe("applyGaze", () => {
	it("moves every eye group", () => {
		const groups = [
			document.createElementNS("http://www.w3.org/2000/svg", "g"),
			document.createElementNS("http://www.w3.org/2000/svg", "g"),
		]
		applyGaze(groups, { x: 2, y: -2 })
		for (const group of groups)
			expect(group.getAttribute("transform")).toBe("translate(2.00 -2.00)")
	})

	it("accepts no groups", () => {
		expect(() => applyGaze([], { x: 0, y: 0 })).not.toThrow()
	})
})

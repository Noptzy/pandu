import { describe, expect, it } from "vitest"
import {
	easeGaze,
	followsPointer,
	GAZE,
	GAZE_CENTER,
	gazeTransform,
	pointerGaze,
	recentersOn,
	saccadeDelay,
	saccadeTarget,
} from "../orb-gaze.ts"

describe("pointerGaze", () => {
	it("looks straight ahead when the pointer is on the face", () => {
		expect(pointerGaze(0, 0)).toEqual({ x: 0, y: 0 })
	})

	it("reaches the full range at the falloff distance and beyond", () => {
		expect(pointerGaze(GAZE.falloff, 0).x).toBeCloseTo(GAZE.range, 10)
		expect(pointerGaze(0, -5000).y).toBeCloseTo(-GAZE.range, 10)
	})

	it("scales linearly inside the falloff distance", () => {
		expect(pointerGaze(GAZE.falloff / 2, 0).x).toBeCloseTo(GAZE.range / 2, 10)
	})

	it("points toward the pointer on a diagonal", () => {
		const point = pointerGaze(300, 300)
		expect(point.x).toBeCloseTo(point.y, 10)
		expect(Math.hypot(point.x, point.y)).toBeCloseTo(GAZE.range, 10)
	})
})

describe("easeGaze", () => {
	it("moves a fixed share of the remaining distance", () => {
		const next = easeGaze({ x: 0, y: 0 }, { x: 10, y: -10 })
		expect(next.x).toBeCloseTo(1.8, 10)
		expect(next.y).toBeCloseTo(-1.8, 10)
	})

	it("stays put when already on target", () => {
		expect(easeGaze({ x: 3, y: 3 }, { x: 3, y: 3 })).toEqual({ x: 3, y: 3 })
	})

	it("converges on the target", () => {
		let point = { x: 0, y: 0 }
		for (let step = 0; step < 60; step += 1) point = easeGaze(point, { x: 5, y: 5 })
		expect(point.x).toBeCloseTo(5, 3)
	})
})

describe("saccadeTarget", () => {
	it("cycles through four glances scaled by the range", () => {
		expect(saccadeTarget(0)).toEqual({ x: -GAZE.range, y: -GAZE.range })
		expect(saccadeTarget(1)).toEqual({ x: GAZE.range, y: -GAZE.range })
		expect(saccadeTarget(4)).toEqual(saccadeTarget(0))
		expect(saccadeTarget(7)).toEqual(saccadeTarget(3))
	})
})

describe("saccadeDelay", () => {
	it("stays between 700 and 1400 milliseconds", () => {
		expect(saccadeDelay(0)).toBe(700)
		expect(saccadeDelay(1)).toBe(1400)
	})
})

describe("gazeTransform", () => {
	it("formats two decimals", () => {
		expect(gazeTransform({ x: 1.23456, y: -0.1 })).toBe("translate(1.23 -0.10)")
		expect(gazeTransform(GAZE_CENTER)).toBe("translate(0.00 0.00)")
	})
})

describe("followsPointer and recentersOn", () => {
	it("tracks the pointer only when enabled and not thinking or failed", () => {
		expect(followsPointer("idle", true)).toBe(true)
		expect(followsPointer("listening", true)).toBe(true)
		expect(followsPointer("idle", false)).toBe(false)
		expect(followsPointer("thinking", true)).toBe(false)
		expect(followsPointer("error", true)).toBe(false)
	})

	it("recenters on every state except thinking and error", () => {
		expect(recentersOn("done")).toBe(true)
		expect(recentersOn("idle")).toBe(true)
		expect(recentersOn("thinking")).toBe(false)
		expect(recentersOn("error")).toBe(false)
	})
})

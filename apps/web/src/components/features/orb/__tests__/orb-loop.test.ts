import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { advancePhase, createOrbLoop, frameDelta, isFrameDue } from "../orb-loop.ts"
import { installFakeFrames } from "./fake-frames.ts"

describe("frame math", () => {
	it("starts with one nominal frame and clamps long gaps", () => {
		expect(frameDelta(500, 0)).toBe(16.7)
		expect(frameDelta(516, 500)).toBe(16)
		expect(frameDelta(5000, 500)).toBe(100)
	})

	it("draws once enough time has gathered", () => {
		expect(isFrameDue(16.7, 16.7)).toBe(true)
		expect(isFrameDue(9, 16)).toBe(true)
		expect(isFrameDue(8, 16)).toBe(false)
	})

	it("wraps the phase after one full duration", () => {
		expect(advancePhase(0, 3500, 7)).toBeCloseTo(0.5, 10)
		expect(advancePhase(0.75, 3500, 7)).toBeCloseTo(0.25, 10)
		expect(advancePhase(0, 7000, 7)).toBe(0)
	})
})

describe("createOrbLoop", () => {
	let frames: ReturnType<typeof installFakeFrames>

	beforeEach(() => {
		frames = installFakeFrames()
	})

	afterEach(() => vi.unstubAllGlobals())

	it("does not schedule anything until started", () => {
		createOrbLoop(vi.fn(), 7)
		expect(frames.pending()).toBe(0)
	})

	it("emits phases in radians and keeps scheduling", () => {
		const onFrame = vi.fn()
		const loop = createOrbLoop(onFrame, 7)
		loop.start()
		expect(loop.isRunning()).toBe(true)
		frames.flush(1000)
		frames.flush(1016.7)
		expect(onFrame).toHaveBeenCalledTimes(2)
		const first = onFrame.mock.calls[0]?.[0] as number
		expect(first).toBeGreaterThan(0)
		expect(first).toBeCloseTo((16.7 / 1000 / 7) * Math.PI * 2, 8)
		expect(frames.pending()).toBe(1)
	})

	it("skips frames that arrive too early", () => {
		const onFrame = vi.fn()
		const loop = createOrbLoop(onFrame, 7)
		loop.start()
		frames.flush(1000)
		frames.flush(1001)
		expect(onFrame).toHaveBeenCalledTimes(1)
		frames.flush(1034)
		expect(onFrame).toHaveBeenCalledTimes(2)
	})

	it("stops cleanly and ignores a second start while running", () => {
		const onFrame = vi.fn()
		const loop = createOrbLoop(onFrame, 7)
		loop.start()
		loop.start()
		expect(frames.pending()).toBe(1)
		loop.stop()
		expect(loop.isRunning()).toBe(false)
		expect(frames.pending()).toBe(0)
		frames.flush(2000)
		expect(onFrame).not.toHaveBeenCalled()
	})

	it("can be stopped when it never started", () => {
		const loop = createOrbLoop(vi.fn(), 7)
		expect(() => loop.stop()).not.toThrow()
	})

	it("keeps its phase across a stop and start", () => {
		const onFrame = vi.fn()
		const loop = createOrbLoop(onFrame, 7)
		loop.start()
		frames.flush(1000)
		loop.stop()
		const before = onFrame.mock.calls[0]?.[0] as number
		loop.start()
		frames.flush(5000)
		frames.flush(5016.7)
		const after = onFrame.mock.calls[1]?.[0] as number
		expect(after).toBeGreaterThan(before)
	})
})

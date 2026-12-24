import { act, render } from "@testing-library/react"
import { StrictMode } from "react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { type CanvasOptions, useOrbCanvas } from "../use-orb-canvas.ts"
import { installFakeFrames } from "./fake-frames.ts"
import { installFakeObservers } from "./fake-observers.ts"
import { createFakeGl, type FakeGl, stubWebgl } from "./fake-webgl.ts"

const COLORS = { body: "#5c3256", edge: "#ece0f0", feature: "#2a1027" }
const BASE: CanvasOptions = {
	state: "idle",
	balance: 0.62,
	colors: COLORS,
	reducedMotion: false,
	tabVisible: true,
}

let gl: FakeGl
let frames: ReturnType<typeof installFakeFrames>
let latest: { unsupported: boolean }

function Probe(props: CanvasOptions) {
	const view = useOrbCanvas(props)
	latest = view
	return view.unsupported ? null : <canvas ref={view.canvasRef} data-testid="orb-canvas" />
}

function flowValues() {
	return gl.uniform1f.mock.calls
		.filter(([location]) => (location as { name: string }).name === "uFlow")
		.map(([, value]) => value)
}

beforeEach(() => {
	gl = createFakeGl()
	stubWebgl(gl)
	frames = installFakeFrames()
})

afterEach(() => {
	vi.restoreAllMocks()
	vi.unstubAllGlobals()
})

describe("useOrbCanvas", () => {
	it("creates the renderer, sizes it, configures it and draws once", () => {
		render(<Probe {...BASE} />)
		expect(gl.useProgram).toHaveBeenCalledTimes(1)
		expect(gl.viewport).toHaveBeenCalledTimes(1)
		expect(gl.uniform3fv).toHaveBeenCalledTimes(1)
		expect(flowValues()).toEqual([0.6])
		expect(gl.drawArrays).toHaveBeenCalledTimes(1)
	})

	it("starts the animation loop and draws on every due frame", () => {
		render(<Probe {...BASE} />)
		expect(frames.pending()).toBe(1)
		const before = gl.drawArrays.mock.calls.length
		frames.flush(1000)
		frames.flush(1017)
		expect(gl.drawArrays.mock.calls.length).toBe(before + 2)
	})

	it("sends a new shader flow when the state changes", () => {
		const { rerender } = render(<Probe {...BASE} />)
		rerender(<Probe {...BASE} state="thinking" />)
		rerender(<Probe {...BASE} state="done" />)
		expect(flowValues()).toEqual([0.6, 0.95, 0.3])
	})

	it("redraws with new colors when the palette changes", () => {
		const { rerender } = render(<Probe {...BASE} />)
		rerender(<Probe {...BASE} colors={{ ...COLORS, body: "#112233" }} />)
		expect(gl.uniform3fv).toHaveBeenCalledTimes(2)
	})

	it("draws a still frame and never animates under reduced motion", () => {
		render(<Probe {...BASE} reducedMotion />)
		expect(frames.pending()).toBe(0)
		expect(gl.drawArrays).toHaveBeenCalledTimes(1)
	})

	it("pauses while the tab is hidden and resumes when shown", () => {
		const { rerender } = render(<Probe {...BASE} tabVisible={false} />)
		expect(frames.pending()).toBe(0)
		rerender(<Probe {...BASE} tabVisible />)
		expect(frames.pending()).toBe(1)
		rerender(<Probe {...BASE} tabVisible={false} />)
		expect(frames.pending()).toBe(0)
	})

	it("stops when scrolled out of view and resumes when it returns", () => {
		const observers = installFakeObservers()
		render(<Probe {...BASE} />)
		const watcher = observers.watchers[0]
		expect(watcher?.options).toEqual({ rootMargin: "120px" })
		act(() => watcher?.callback([{ isIntersecting: false }]))
		expect(frames.pending()).toBe(0)
		act(() => watcher?.callback([{ isIntersecting: true }]))
		expect(frames.pending()).toBe(1)
	})

	it("ignores an observer call without entries", () => {
		const observers = installFakeObservers()
		render(<Probe {...BASE} />)
		act(() => observers.watchers[0]?.callback([]))
		expect(frames.pending()).toBe(1)
	})

	it("redraws when the canvas is resized", () => {
		const observers = installFakeObservers()
		vi.spyOn(HTMLCanvasElement.prototype, "getBoundingClientRect").mockReturnValue({
			width: 64,
			height: 64,
		} as DOMRect)
		render(<Probe {...BASE} reducedMotion />)
		const drawn = gl.drawArrays.mock.calls.length
		act(() => observers.resizers[0]?.callback())
		expect(gl.drawArrays.mock.calls.length).toBe(drawn)
		vi.spyOn(HTMLCanvasElement.prototype, "getBoundingClientRect").mockReturnValue({
			width: 128,
			height: 128,
		} as DOMRect)
		act(() => observers.resizers[0]?.callback())
		expect(gl.drawArrays.mock.calls.length).toBe(drawn + 1)
	})

	it("reports unsupported when WebGL is unavailable", () => {
		stubWebgl(null)
		render(<Probe {...BASE} />)
		expect(latest.unsupported).toBe(true)
		expect(frames.pending()).toBe(0)
	})

	it("cleans up the loop, observers and program on unmount", () => {
		const observers = installFakeObservers()
		const { unmount } = render(<Probe {...BASE} />)
		unmount()
		expect(frames.pending()).toBe(0)
		expect(gl.deleteProgram).toHaveBeenCalledTimes(1)
		expect(observers.resizers[0]?.disconnect).toHaveBeenCalled()
		expect(observers.watchers[0]?.disconnect).toHaveBeenCalled()
	})

	it("survives a double mount and sets the size again for the new program", () => {
		render(
			<StrictMode>
				<Probe {...BASE} />
			</StrictMode>,
		)
		expect(gl.deleteProgram).toHaveBeenCalledTimes(1)
		expect(gl.uniform2f).toHaveBeenCalledTimes(2)
		expect(frames.pending()).toBe(1)
	})
})

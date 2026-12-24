import { afterEach, describe, expect, it, vi } from "vitest"
import { createOrbRenderer } from "../orb-renderer.ts"
import { ORB_SHADER_DEFAULTS } from "../orb-shader.ts"
import { createFakeGl, stubWebgl } from "./fake-webgl.ts"

function canvasWithSize(width: number, height: number) {
	const canvas = document.createElement("canvas")
	canvas.getBoundingClientRect = () => ({ width, height }) as DOMRect
	return canvas
}

afterEach(() => {
	vi.restoreAllMocks()
	vi.unstubAllGlobals()
})

describe("createOrbRenderer", () => {
	it("returns null when WebGL 2 is not available", () => {
		stubWebgl(null)
		expect(createOrbRenderer(document.createElement("canvas"))).toBeNull()
	})

	it("returns null and cleans up when a shader fails to compile", () => {
		const gl = createFakeGl()
		gl.getShaderParameter.mockReturnValue(false)
		stubWebgl(gl)
		expect(createOrbRenderer(document.createElement("canvas"))).toBeNull()
		expect(gl.deleteShader).toHaveBeenCalled()
		expect(gl.linkProgram).not.toHaveBeenCalled()
	})

	it("returns null and deletes the program when linking fails", () => {
		const gl = createFakeGl()
		gl.getProgramParameter.mockReturnValue(false)
		stubWebgl(gl)
		expect(createOrbRenderer(document.createElement("canvas"))).toBeNull()
		expect(gl.deleteProgram).toHaveBeenCalledTimes(1)
	})

	it("returns null when the context cannot create a program", () => {
		const gl = createFakeGl()
		gl.createProgram.mockReturnValue(null as never)
		stubWebgl(gl)
		expect(createOrbRenderer(document.createElement("canvas"))).toBeNull()
	})

	it("requests a transparent low power context", () => {
		const spy = stubWebgl(createFakeGl())
		createOrbRenderer(document.createElement("canvas"))
		expect(spy).toHaveBeenCalledWith("webgl2", {
			alpha: true,
			antialias: false,
			depth: false,
			powerPreference: "low-power",
			premultipliedAlpha: true,
			stencil: false,
		})
	})

	it("activates the program and turns off depth and blending", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		createOrbRenderer(document.createElement("canvas"))
		expect(gl.useProgram).toHaveBeenCalledTimes(1)
		expect(gl.disable).toHaveBeenCalledWith(gl.DEPTH_TEST)
		expect(gl.disable).toHaveBeenCalledWith(gl.BLEND)
	})
})

describe("renderer", () => {
	it("uploads every uniform on configure", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		const renderer = createOrbRenderer(document.createElement("canvas"))
		renderer?.configure(ORB_SHADER_DEFAULTS, [
			[0.38, 0.07, -0.04],
			[0.92, 0.02, -0.02],
		])
		expect(gl.uniform3fv).toHaveBeenCalledTimes(1)
		expect(gl.uniform3f).toHaveBeenCalledWith({ name: "uLight" }, -0.6, -1, 0.65)
		expect(gl.uniform1f).toHaveBeenCalledWith({ name: "uCount" }, 2)
		expect(gl.uniform1f).toHaveBeenCalledWith({ name: "uFlow" }, 0.6)
		expect(gl.uniform1f).toHaveBeenCalledTimes(19)
	})

	it("sizes the drawing buffer by the capped pixel ratio", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		vi.stubGlobal("devicePixelRatio", 3)
		const canvas = canvasWithSize(100, 50)
		const renderer = createOrbRenderer(canvas)
		expect(renderer?.resize()).toBe(true)
		expect([canvas.width, canvas.height]).toEqual([200, 100])
		expect(gl.viewport).toHaveBeenCalledWith(0, 0, 200, 100)
		expect(gl.uniform2f).toHaveBeenCalledWith({ name: "uRes" }, 200, 100)
	})

	it("reports no change when the size is the same", () => {
		stubWebgl(createFakeGl())
		const renderer = createOrbRenderer(canvasWithSize(40, 40))
		expect(renderer?.resize()).toBe(true)
		expect(renderer?.resize()).toBe(false)
	})

	it("still applies the size to a second renderer on an already sized canvas", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		const canvas = canvasWithSize(40, 40)
		createOrbRenderer(canvas)?.resize()
		gl.uniform2f.mockClear()
		expect(createOrbRenderer(canvas)?.resize()).toBe(true)
		expect(gl.uniform2f).toHaveBeenCalledTimes(1)
	})

	it("never makes a zero sized buffer", () => {
		stubWebgl(createFakeGl())
		const canvas = canvasWithSize(0, 0)
		createOrbRenderer(canvas)?.resize()
		expect([canvas.width, canvas.height]).toEqual([1, 1])
	})

	it("sets the phase and draws a cleared full-screen triangle", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		const renderer = createOrbRenderer(document.createElement("canvas"))
		renderer?.setPhase(1.5)
		renderer?.draw()
		expect(gl.uniform1f).toHaveBeenCalledWith({ name: "uPhase" }, 1.5)
		expect(gl.clearColor).toHaveBeenCalledWith(0, 0, 0, 0)
		expect(gl.drawArrays).toHaveBeenCalledWith(gl.TRIANGLES, 0, 3)
	})

	it("deletes the program on destroy", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		createOrbRenderer(document.createElement("canvas"))?.destroy()
		expect(gl.deleteProgram).toHaveBeenCalledTimes(1)
	})
})

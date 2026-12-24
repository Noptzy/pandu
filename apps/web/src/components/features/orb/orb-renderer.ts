import {
	computeOrbUniforms,
	ORB_FRAGMENT_SHADER,
	ORB_UNIFORM_NAMES,
	ORB_VERTEX_SHADER,
	type OrbShaderConfig,
	type OrbUniformName,
} from "./orb-shader.ts"
import type { OrbLab } from "./orb-types.ts"

const CONTEXT_OPTIONS: WebGLContextAttributes = {
	alpha: true,
	antialias: false,
	depth: false,
	powerPreference: "low-power",
	premultipliedAlpha: true,
	stencil: false,
}

const MAX_PIXEL_RATIO = 2
const BIND_PROGRAM = "useProgram"

export interface OrbRenderer {
	configure(config: OrbShaderConfig, stops: readonly OrbLab[]): void
	resize(): boolean
	setPhase(radians: number): void
	draw(): void
	destroy(): void
}

function compile(gl: WebGL2RenderingContext, type: number, source: string): WebGLShader | null {
	const shader = gl.createShader(type)
	if (!shader) return null
	gl.shaderSource(shader, source)
	gl.compileShader(shader)
	if (gl.getShaderParameter(shader, gl.COMPILE_STATUS)) return shader
	gl.deleteShader(shader)
	return null
}

function link(gl: WebGL2RenderingContext): WebGLProgram | null {
	const vertex = compile(gl, gl.VERTEX_SHADER, ORB_VERTEX_SHADER)
	const fragment = compile(gl, gl.FRAGMENT_SHADER, ORB_FRAGMENT_SHADER)
	const program = gl.createProgram()
	if (!vertex || !fragment || !program) {
		if (vertex) gl.deleteShader(vertex)
		if (fragment) gl.deleteShader(fragment)
		return null
	}
	gl.attachShader(program, vertex)
	gl.attachShader(program, fragment)
	gl.linkProgram(program)
	gl.deleteShader(vertex)
	gl.deleteShader(fragment)
	if (gl.getProgramParameter(program, gl.LINK_STATUS)) return program
	gl.deleteProgram(program)
	return null
}

function activate(gl: WebGL2RenderingContext, program: WebGLProgram) {
	gl[BIND_PROGRAM](program)
	gl.disable(gl.DEPTH_TEST)
	gl.disable(gl.BLEND)
}

export function createOrbRenderer(canvas: HTMLCanvasElement): OrbRenderer | null {
	const gl = canvas.getContext("webgl2", CONTEXT_OPTIONS)
	if (!gl) return null
	const program = link(gl)
	if (!program) return null
	activate(gl, program)

	const locations = {} as Record<OrbUniformName, WebGLUniformLocation | null>
	for (const name of ORB_UNIFORM_NAMES) locations[name] = gl.getUniformLocation(program, name)

	let width = 0
	let height = 0

	return {
		configure(config, stops) {
			const values = computeOrbUniforms(config, stops)
			gl.uniform3fv(locations.uLab, values.lab)
			gl.uniform3f(locations.uLight, ...values.light)
			for (const [name, value] of Object.entries(values.scalars)) {
				gl.uniform1f(locations[name as OrbUniformName], value)
			}
		},
		resize() {
			const ratio = Math.min(window.devicePixelRatio || 1, MAX_PIXEL_RATIO)
			const rect = canvas.getBoundingClientRect()
			const nextWidth = Math.max(1, Math.round(rect.width * ratio))
			const nextHeight = Math.max(1, Math.round(rect.height * ratio))
			if (nextWidth === width && nextHeight === height) return false
			width = nextWidth
			height = nextHeight
			if (canvas.width !== width) canvas.width = width
			if (canvas.height !== height) canvas.height = height
			gl.viewport(0, 0, width, height)
			gl.uniform2f(locations.uRes, width, height)
			return true
		},
		setPhase(radians) {
			gl.uniform1f(locations.uPhase, radians)
		},
		draw() {
			gl.clearColor(0, 0, 0, 0)
			gl.clear(gl.COLOR_BUFFER_BIT)
			gl.drawArrays(gl.TRIANGLES, 0, 3)
		},
		destroy() {
			gl.deleteProgram(program)
		},
	}
}

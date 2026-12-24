import { vi } from "vitest"

export function createFakeGl() {
	return {
		VERTEX_SHADER: 35633,
		FRAGMENT_SHADER: 35632,
		COMPILE_STATUS: 35713,
		LINK_STATUS: 35714,
		DEPTH_TEST: 2929,
		BLEND: 3042,
		COLOR_BUFFER_BIT: 16384,
		TRIANGLES: 4,
		createShader: vi.fn(() => ({})),
		shaderSource: vi.fn(),
		compileShader: vi.fn(),
		getShaderParameter: vi.fn(() => true),
		deleteShader: vi.fn(),
		createProgram: vi.fn(() => ({})),
		attachShader: vi.fn(),
		linkProgram: vi.fn(),
		getProgramParameter: vi.fn(() => true),
		deleteProgram: vi.fn(),
		useProgram: vi.fn(),
		disable: vi.fn(),
		getUniformLocation: vi.fn((_program: unknown, name: string) => ({ name })),
		uniform1f: vi.fn(),
		uniform2f: vi.fn(),
		uniform3f: vi.fn(),
		uniform3fv: vi.fn(),
		viewport: vi.fn(),
		clearColor: vi.fn(),
		clear: vi.fn(),
		drawArrays: vi.fn(),
	}
}

export type FakeGl = ReturnType<typeof createFakeGl>

export function stubWebgl(gl: FakeGl | null) {
	return vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((() => gl) as never)
}

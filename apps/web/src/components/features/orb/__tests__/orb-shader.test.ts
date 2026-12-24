import { describe, expect, it } from "vitest"
import {
	computeOrbUniforms,
	ORB_FRAGMENT_SHADER,
	ORB_SHADER_DEFAULTS,
	ORB_UNIFORM_NAMES,
	ORB_VERTEX_SHADER,
} from "../orb-shader.ts"
import type { OrbLab } from "../orb-types.ts"

const PLUM: OrbLab = [0.384, 0.071, -0.037]
const PALE: OrbLab = [0.921, 0.018, -0.017]
const THIRD: OrbLab = [0.5, 0.1, 0.1]

describe("shader sources", () => {
	it("targets WebGL 2 in both stages", () => {
		expect(ORB_VERTEX_SHADER.startsWith("#version 300 es")).toBe(true)
		expect(ORB_FRAGMENT_SHADER.startsWith("#version 300 es")).toBe(true)
	})

	it("declares every uniform the renderer looks up", () => {
		for (const name of ORB_UNIFORM_NAMES) {
			expect(ORB_FRAGMENT_SHADER).toMatch(new RegExp(`uniform [a-z0-9]+ ${name}\\b`))
		}
	})

	it("writes premultiplied color to the output", () => {
		expect(ORB_FRAGMENT_SHADER).toContain("fragColor = vec4(outCol * alpha, alpha);")
	})

	it("draws a full-screen triangle without vertex buffers", () => {
		expect(ORB_VERTEX_SHADER).toContain("gl_VertexID")
	})
})

describe("ORB_SHADER_DEFAULTS", () => {
	it("keeps the prototype tuning", () => {
		expect(ORB_SHADER_DEFAULTS.duration).toBe(7)
		expect(ORB_SHADER_DEFAULTS.rim).toBe(1.3)
		expect(ORB_SHADER_DEFAULTS.refraction).toBe(0.25)
		expect(ORB_SHADER_DEFAULTS.softness).toBe(0.005)
		expect(ORB_SHADER_DEFAULTS.lightX).toBe(-0.6)
		expect(ORB_SHADER_DEFAULTS.lightY).toBe(-1)
	})
})

describe("computeOrbUniforms", () => {
	it("pads missing stops with the last stop", () => {
		const { lab, scalars } = computeOrbUniforms(ORB_SHADER_DEFAULTS, [PLUM, PALE])
		expect(scalars.uCount).toBe(2)
		expect(lab).toHaveLength(12)
		expect([...lab.slice(0, 3)]).toEqual([...new Float32Array(PLUM)])
		expect([...lab.slice(3, 6)]).toEqual([...new Float32Array(PALE)])
		expect([...lab.slice(9, 12)]).toEqual([...new Float32Array(PALE)])
	})

	it("uses at most four stops", () => {
		const stops = [PLUM, PALE, THIRD, PLUM, PALE]
		expect(computeOrbUniforms(ORB_SHADER_DEFAULTS, stops).scalars.uCount).toBe(4)
	})

	it("keeps a ramp of two even with one stop", () => {
		const { lab, scalars } = computeOrbUniforms(ORB_SHADER_DEFAULTS, [PLUM])
		expect(scalars.uCount).toBe(2)
		expect([...lab.slice(3, 6)]).toEqual([...new Float32Array(PLUM)])
	})

	it("falls back to a neutral color without stops", () => {
		const { lab, scalars } = computeOrbUniforms(ORB_SHADER_DEFAULTS, [])
		expect(scalars.uCount).toBe(2)
		expect([...lab.slice(0, 3)]).toEqual([1, 0, 0])
	})

	it("maps balance to the exponent used by the prototype", () => {
		const at = (balance: number) =>
			computeOrbUniforms({ ...ORB_SHADER_DEFAULTS, balance }, [PLUM]).scalars.uBalance
		expect(at(0.5)).toBe(1)
		expect(at(0)).toBe(5)
		expect(at(1)).toBeCloseTo(0.2, 10)
		expect(at(0.62)).toBeCloseTo(5 ** -0.24, 10)
	})

	it("clamps the blob scale so it never divides by zero", () => {
		const at = (blobScale: number) =>
			computeOrbUniforms({ ...ORB_SHADER_DEFAULTS, blobScale }, [PLUM]).scalars.uScaleN
		expect(at(3)).toBeCloseTo(1.45 / 3, 10)
		expect(at(0)).toBeCloseTo(29, 10)
		expect(at(-4)).toBeCloseTo(29, 10)
	})

	it("passes the light direction with a fixed depth", () => {
		expect(computeOrbUniforms(ORB_SHADER_DEFAULTS, [PLUM]).light).toEqual([-0.6, -1, 0.65])
	})

	it("forwards the remaining tuning values untouched", () => {
		const { scalars } = computeOrbUniforms(
			{ ...ORB_SHADER_DEFAULTS, flow: 0.95, turbulence: 0.8, glow: 0.2 },
			[PLUM],
		)
		expect(scalars.uFlow).toBe(0.95)
		expect(scalars.uTurb).toBe(0.8)
		expect(scalars.uGlow).toBe(0.2)
		expect(scalars.uAberr).toBe(0.8)
		expect(scalars.uSpec).toBe(0.2)
	})
})

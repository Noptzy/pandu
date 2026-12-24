import { describe, expect, it } from "vitest"
import {
	DEFAULT_BALANCE,
	EXPRESSIONS,
	eyeLayouts,
	STATE_EXPRESSION,
	shaderConfigFor,
} from "../orb-expression.ts"
import { ORB_SHADER_DEFAULTS } from "../orb-shader.ts"
import { ORB_STATES, type OrbState } from "../orb-types.ts"

describe("STATE_EXPRESSION", () => {
	it("maps every state to a known expression", () => {
		for (const state of ORB_STATES) expect(EXPRESSIONS[STATE_EXPRESSION[state]]).toBeDefined()
	})

	it("uses the prototype pairing", () => {
		expect(STATE_EXPRESSION).toEqual({
			idle: "neutral",
			listening: "alert",
			thinking: "doubtful",
			streaming: "focused",
			done: "content",
			error: "cross",
		})
	})
})

describe("eyeLayouts", () => {
	it("places the neutral eyes symmetrically around the center", () => {
		const [left, right] = eyeLayouts("idle")
		expect(left).toMatchObject({ key: "left", x: 28.5, y: 44, width: 11, height: 26, rx: 5.5 })
		expect(right).toMatchObject({ key: "right", x: 60.5, y: 44, width: 11, height: 26, rx: 5.5 })
		expect(left.transform).toBe("rotate(0 34 57)")
		expect(right.origin).toBe("66px 57px")
	})

	it("opens the eyes wider and higher when listening", () => {
		const [left] = eyeLayouts("listening")
		expect(left.height).toBeCloseTo(31.2, 10)
		expect(left.width).toBeCloseTo(11.55, 10)
		expect(left.y).toBeCloseTo(44 + (26 - 31.2) / 2 - 1, 10)
	})

	it("squints into thin wide eyes when done", () => {
		const [left, right] = eyeLayouts("done")
		expect(left.height).toBeCloseTo(4.16, 10)
		expect(left.width).toBeCloseTo(13.75, 10)
		expect(left.rx).toBeCloseTo(2.08, 10)
		expect(right.y).toBeCloseTo(44 + (26 - 4.16) / 2 + 2, 10)
	})

	it("tilts the eyes in opposite directions on error", () => {
		const [left, right] = eyeLayouts("error")
		expect(left.transform.startsWith("rotate(18 ")).toBe(true)
		expect(right.transform.startsWith("rotate(-18 ")).toBe(true)
	})

	it("makes only the right eye doubtful while thinking", () => {
		const [left, right] = eyeLayouts("thinking")
		expect(left.height).toBe(26)
		expect(right.height).toBeCloseTo(11.7, 10)
		expect(right.transform.startsWith("rotate(-14 ")).toBe(true)
	})

	it("never lets an eye collapse below half a unit", () => {
		for (const state of ORB_STATES) {
			for (const eye of eyeLayouts(state)) expect(eye.height).toBeGreaterThanOrEqual(0.5)
		}
	})

	it("returns a finite layout for every state", () => {
		for (const state of ORB_STATES) {
			for (const eye of eyeLayouts(state)) {
				for (const value of [eye.x, eye.y, eye.width, eye.height, eye.rx]) {
					expect(Number.isFinite(value)).toBe(true)
				}
			}
		}
	})

	it("falls back to neutral eyes for an unknown state", () => {
		expect(eyeLayouts("mystery" as OrbState)).toEqual(eyeLayouts("idle"))
	})
})

describe("shaderConfigFor", () => {
	it("speeds the flow up while thinking", () => {
		const config = shaderConfigFor("thinking", DEFAULT_BALANCE)
		expect(config.flow).toBe(0.95)
		expect(config.turbulence).toBe(0.8)
	})

	it("slows the flow down when done", () => {
		const config = shaderConfigFor("done", DEFAULT_BALANCE)
		expect(config.flow).toBe(0.3)
		expect(config.turbulence).toBe(0.4)
	})

	it("keeps the resting flow for every other state", () => {
		for (const state of ["idle", "listening", "streaming", "error"] as const) {
			const config = shaderConfigFor(state, DEFAULT_BALANCE)
			expect(config.flow).toBe(0.6)
			expect(config.turbulence).toBe(0.4)
		}
	})

	it("applies the face balance on top of the shader defaults", () => {
		expect(DEFAULT_BALANCE).toBe(0.62)
		const config = shaderConfigFor("idle", 0.3)
		expect(config.balance).toBe(0.3)
		expect(config.rim).toBe(ORB_SHADER_DEFAULTS.rim)
		expect(config.glow).toBe(0)
	})
})

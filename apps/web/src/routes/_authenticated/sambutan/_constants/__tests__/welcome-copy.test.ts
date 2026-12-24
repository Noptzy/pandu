import { describe, expect, it } from "vitest"
import { WELCOME_ACTIONS, WELCOME_ERRORS, WELCOME_STEPS } from "../welcome-copy.ts"

describe("welcome copy", () => {
	it("defines four steps with unique heading ids", () => {
		expect(WELCOME_STEPS).toHaveLength(4)
		expect(new Set(WELCOME_STEPS.map((step) => step.headingId)).size).toBe(4)
	})

	it("labels the primary button for every step", () => {
		expect(WELCOME_ACTIONS.next).toEqual(["Lanjut", "Lanjut", "Lihat hasil", "Mulai pakai PANDU"])
	})

	it("explains each missing answer with a title, a sentence and an inline line", () => {
		for (const key of ["stage", "areaId", "fnbType"] as const) {
			const copy = WELCOME_ERRORS[key]
			expect(copy.title).not.toBe("")
			expect(copy.text.endsWith(".")).toBe(true)
			expect(copy.inline).not.toBe("")
		}
	})

	it("never mentions the server in a user message", () => {
		expect(JSON.stringify(WELCOME_ERRORS)).not.toMatch(/server|status|http|error/i)
	})
})

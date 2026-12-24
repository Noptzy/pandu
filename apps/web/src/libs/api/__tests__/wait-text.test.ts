import { describe, expect, it } from "vitest"
import { waitText } from "../wait-text.ts"

describe("waitText", () => {
	it.each([
		[1, "1 detik"],
		[59, "59 detik"],
		[60, "1 menit"],
		[61, "2 menit"],
		[300, "5 menit"],
		[3600, "60 menit"],
	])("writes %i seconds as %s", (seconds, text) => {
		expect(waitText(seconds)).toBe(text)
	})

	it.each([0, -5, 0.2, Number.NaN])("never says zero or negative for %s", (seconds) => {
		expect(waitText(seconds)).toMatch(/^\d+ (detik|menit)$/)
		expect(waitText(seconds)).not.toMatch(/^0|^-/)
	})

	it("rounds a fraction up", () => {
		expect(waitText(1.2)).toBe("2 detik")
	})
})

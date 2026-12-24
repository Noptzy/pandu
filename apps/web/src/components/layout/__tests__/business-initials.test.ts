import { describe, expect, it } from "vitest"
import { businessInitials } from "../business-initials.ts"

describe("businessInitials", () => {
	it("takes the first letter of the first two words", () => {
		expect(businessInitials("Kopi Senja")).toBe("KS")
		expect(businessInitials("Warung Makan Bu Tini")).toBe("WM")
	})

	it("uses one letter for a one word name", () => {
		expect(businessInitials("Seblak")).toBe("S")
	})

	it("writes the letters in capitals", () => {
		expect(businessInitials("kopi senja")).toBe("KS")
	})

	it("ignores extra spaces around and between words", () => {
		expect(businessInitials("   kopi    senja  ")).toBe("KS")
	})

	it("returns nothing for an empty or blank name", () => {
		expect(businessInitials("")).toBe("")
		expect(businessInitials("    ")).toBe("")
	})

	it("keeps a whole emoji instead of cutting it in half", () => {
		expect(businessInitials("☕ Kopi")).toBe("☕K")
		expect(businessInitials("🍜 Mie")).toBe("🍜M")
	})
})

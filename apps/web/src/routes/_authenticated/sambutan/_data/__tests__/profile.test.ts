import { describe, expect, it } from "vitest"
import { profileOf } from "../profile.ts"

describe("profileOf", () => {
	it.each([
		["kopi", "coffee"],
		["minuman", "coffee"],
		["makan", "eatery"],
		["roti", "eatery"],
		["camilan", "eatery"],
		["online", "eatery"],
	] as const)("scores %s with the %s profile", (type, profile) => {
		expect(profileOf(type)).toBe(profile)
	})

	it("falls back to the coffee profile before a type is chosen", () => {
		expect(profileOf(null)).toBe("coffee")
	})
})

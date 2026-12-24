import { describe, expect, it } from "vitest"
import { isPath, isUnder, normalizePath } from "../path-match.ts"

describe("normalizePath", () => {
	it.each([
		["/Masuk", "/masuk"],
		["/MASUK/", "/masuk"],
		["/", "/"],
		["//", "/"],
		["", "/"],
		["/%4Dasuk", "/masuk"],
		["/%E0%A4%A", "/%e0%a4%a"],
	])("turns %s into %s", (input, expected) => {
		expect(normalizePath(input)).toBe(expected)
	})
})

describe("isPath", () => {
	it("ignores case, trailing slashes and percent-encoded letters", () => {
		expect(isPath("/Sambutan/", "/sambutan")).toBe(true)
		expect(isPath("/SAMBUTAN", "/sambutan")).toBe(true)
		expect(isPath("/s%61mbutan", "/sambutan")).toBe(true)
	})

	it("does not match a path that only starts like the target", () => {
		expect(isPath("/sambutan-lain", "/sambutan")).toBe(false)
		expect(isPath("/sambutan/x", "/sambutan")).toBe(false)
	})
})

describe("isUnder", () => {
	it("matches the page itself and everything below it, in any case", () => {
		expect(isUnder("/MASUK", "/masuk")).toBe(true)
		expect(isUnder("/Masuk/lagi", "/masuk")).toBe(true)
		expect(isUnder("/masuk/", "/masuk")).toBe(true)
	})

	it("does not match a sibling that shares the prefix", () => {
		expect(isUnder("/masuklah", "/masuk")).toBe(false)
		expect(isUnder("/", "/masuk")).toBe(false)
	})
})

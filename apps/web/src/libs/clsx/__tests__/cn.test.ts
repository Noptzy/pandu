import { describe, expect, it } from "vitest"
import { cn } from "../cn.ts"

describe("cn", () => {
	it("joins plain class names with a single space", () => {
		expect(cn("flex", "items-center")).toBe("flex items-center")
	})

	it("lets the later utility win when two utilities conflict", () => {
		expect(cn("px-2", "px-4")).toBe("px-4")
		expect(cn("text-red-500", "text-blue-500")).toBe("text-blue-500")
	})

	it("keeps utilities that do not conflict", () => {
		expect(cn("px-2", "py-4")).toBe("px-2 py-4")
	})

	it("resolves a shorthand against a more specific utility", () => {
		expect(cn("p-2", "px-4")).toBe("p-2 px-4")
		expect(cn("px-4", "p-2")).toBe("p-2")
	})

	it("drops every falsy value", () => {
		expect(cn("flex", false, null, undefined, 0, "")).toBe("flex")
	})

	it("applies object and array syntax", () => {
		expect(cn({ hidden: true, block: false }, ["mt-2", { "mt-4": true }])).toBe("hidden mt-4")
	})

	it("returns an empty string for no input", () => {
		expect(cn()).toBe("")
	})

	it("returns an empty string when every input is falsy", () => {
		expect(cn(false, null, undefined, "")).toBe("")
	})

	it("collapses repeated whitespace and trims the result", () => {
		expect(cn("  flex   ", " items-center ")).toBe("flex items-center")
	})
})

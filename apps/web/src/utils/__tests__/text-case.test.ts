import { describe, expect, it } from "vitest"
import { lowerFirst, upperFirst } from "../text-case.ts"

describe("lowerFirst", () => {
	it("mengecilkan huruf pertama saja", () => {
		expect(lowerFirst("Daya Beli")).toBe("daya Beli")
		expect(lowerFirst("")).toBe("")
	})
})

describe("upperFirst", () => {
	it("membesarkan huruf pertama saja", () => {
		expect(upperFirst("kedai kopi")).toBe("Kedai kopi")
		expect(upperFirst("1 kafe")).toBe("1 kafe")
		expect(upperFirst("")).toBe("")
	})
})

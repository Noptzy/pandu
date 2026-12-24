import { describe, expect, it } from "vitest"
import { classOfRank, toAreaClass } from "../area-class.ts"

describe("toAreaClass", () => {
	it("meneruskan kelas 0 sampai 4", () => {
		expect([0, 1, 2, 3, 4].map(toAreaClass)).toEqual([0, 1, 2, 3, 4])
	})

	it("menjepit nilai di luar rentang", () => {
		expect(toAreaClass(7)).toBe(4)
		expect(toAreaClass(-3)).toBe(0)
		expect(toAreaClass(Number.POSITIVE_INFINITY)).toBe(0)
	})

	it("membulatkan pecahan dan menolak bukan angka", () => {
		expect(toAreaClass(2.6)).toBe(3)
		expect(toAreaClass(Number.NaN)).toBe(0)
	})
})

describe("classOfRank", () => {
	it("membagi 30 peringkat menjadi lima kelas berisi enam", () => {
		const classes = Array.from({ length: 30 }, (_, index) => classOfRank(index + 1))
		for (let level = 0; level < 5; level++) {
			expect(classes.filter((value) => value === 4 - level)).toHaveLength(6)
		}
		expect(classOfRank(1)).toBe(4)
		expect(classOfRank(6)).toBe(4)
		expect(classOfRank(7)).toBe(3)
		expect(classOfRank(30)).toBe(0)
	})

	it("menjepit peringkat yang tidak masuk akal", () => {
		expect(classOfRank(0)).toBe(4)
		expect(classOfRank(-10)).toBe(4)
		expect(classOfRank(500)).toBe(0)
		expect(classOfRank(Number.NaN)).toBe(0)
	})
})

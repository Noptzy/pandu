import { describe, expect, it } from "vitest"
import { toMapSearch } from "../map-search.ts"

describe("toMapSearch", () => {
	it("membuka tab banding untuk dua kecamatan atau lebih", () => {
		expect(toMapSearch({ mode: "makan", select: 1, compare: [1, 2] })).toEqual({
			mode: "makan",
			tab: "banding",
		})
	})

	it("membuka satu kecamatan", () => {
		expect(toMapSearch({ mode: "kopi", select: 7, compare: [7] })).toEqual({
			mode: "kopi",
			area: 7,
		})
	})

	it("tidak meneruskan mode sebaran dan pilihan kosong", () => {
		expect(toMapSearch({ mode: "sebaran", select: null, compare: [] })).toEqual({})
		expect(toMapSearch({ mode: null, select: null, compare: [] })).toEqual({})
	})
})

import { AREA_SUMMARIES } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { letterAt, toCompareChips } from "../compare-chips.ts"

describe("letterAt", () => {
	it("memberi huruf A, B, C lalu angka bila lebih dari tiga", () => {
		expect([0, 1, 2, 3].map(letterAt)).toEqual(["A", "B", "C", "4"])
	})
})

describe("toCompareChips", () => {
	it("menyusun huruf, nama, dan label hapus menurut urutan pilihan", () => {
		expect(toCompareChips([1, 15], AREA_SUMMARIES)).toEqual([
			{
				id: 1,
				letter: "A",
				name: "Coblong",
				removeLabel: "Keluarkan Coblong",
				removeTarget: "remove-1",
			},
			{
				id: 15,
				letter: "B",
				name: "Kiaracondong",
				removeLabel: "Keluarkan Kiaracondong",
				removeTarget: "remove-15",
			},
		])
	})

	it("memberi nama cadangan bila nomor tidak ada di daftar", () => {
		expect(toCompareChips([999], AREA_SUMMARIES)[0]?.name).toBe("Kecamatan 999")
	})

	it("mengembalikan daftar kosong untuk pilihan kosong", () => {
		expect(toCompareChips([], AREA_SUMMARIES)).toEqual([])
	})
})

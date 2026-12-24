import {
	makePriority,
	SEEDS,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import {
	PRESET_WEIGHTS,
	type WeightMap,
} from "@web/routes/_authenticated/app/produksi/_constants/criteria.ts"
import { describe, expect, it } from "vitest"
import { previewRanking } from "../ranking-preview.ts"

const MARGIN_ONLY: WeightMap = { jual: 0, margin: 100, tumbuh: 0, putar: 0, biaya: 0, basi: 0 }

describe("previewRanking", () => {
	it("menghitung skor sama dengan server untuk bobot tersimpan", () => {
		const priority = makePriority()
		const rows = previewRanking(priority, PRESET_WEIGHTS.terlaris) ?? []
		expect(rows.map((row) => row.name)).toEqual(priority.items.map((item) => item.name))
		expect(rows[0]).toMatchObject({ rank: 1, isLead: true, movement: "Tetap" })
		expect(rows[0]?.score).toBe(priority.items[0]?.score.toFixed(2).replace(".", ","))
	})

	it("menyebut naik dan turun dibanding fokus terlaris", () => {
		const seeds = [
			{ name: "Laris", ratings: [1, 0.2, 1, 1, 1, 1] },
			{ name: "Untung", ratings: [0.2, 1, 0.2, 0.2, 0.2, 0.2] },
		]
		const priority = makePriority({}, PRESET_WEIGHTS.terlaris, seeds)
		const rows = previewRanking(priority, MARGIN_ONLY) ?? []
		expect(rows.map((row) => [row.name, row.movement])).toEqual([
			["Untung", "Naik 1"],
			["Laris", "Turun 1"],
		])
	})

	it("menaruh menu tanpa penjualan paling bawah", () => {
		const unsold = { name: "Aaa Baru", ratings: [0, 0, 0, 0, 0, 0], dailySales: 0 }
		const zero = { name: "Zzz", ratings: [0, 0, 0, 0, 0, 0] }
		const priority = makePriority({}, PRESET_WEIGHTS.terlaris, [unsold, zero])
		const rows = previewRanking(priority, PRESET_WEIGHTS.untung) ?? []
		expect(rows.map((row) => row.name)).toEqual(["Zzz", "Aaa Baru"])
	})

	it("tidak menebak nilai kriteria yang bobot tersimpannya nol", () => {
		const priority = makePriority({}, MARGIN_ONLY)
		expect(previewRanking(priority, PRESET_WEIGHTS.terlaris)).toBeNull()
		const rows = previewRanking(priority, MARGIN_ONLY) ?? []
		expect(rows).toHaveLength(SEEDS.length)
		expect(rows.every((row) => row.movement === null)).toBe(true)
	})

	it("memberi daftar kosong untuk menu kosong", () => {
		expect(previewRanking(makePriority({}, PRESET_WEIGHTS.terlaris, []), MARGIN_ONLY)).toEqual([])
	})
})

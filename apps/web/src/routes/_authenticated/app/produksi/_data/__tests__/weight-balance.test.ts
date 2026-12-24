import {
	CRITERIA,
	PRESET_IDS,
	PRESET_WEIGHTS,
	type WeightMap,
} from "@web/routes/_authenticated/app/produksi/_constants/criteria.ts"
import { describe, expect, it } from "vitest"
import { balanceWeights, sliderMax, totalWeight, toWeightMap } from "../weight-balance.ts"

const BASE = PRESET_WEIGHTS.terlaris
const ONLY_TWO: WeightMap = { jual: 60, margin: 40, tumbuh: 0, putar: 0, biaya: 0, basi: 0 }
const LOPSIDED: WeightMap = { jual: 100, margin: 0, tumbuh: 0, putar: 0, biaya: 0, basi: 0 }

describe("balanceWeights", () => {
	it("selalu berjumlah 100 untuk setiap kriteria, nilai, dan preset", () => {
		for (const preset of PRESET_IDS) {
			for (const { key } of CRITERIA) {
				for (let value = 0; value <= 60; value += 5) {
					const next = balanceWeights(PRESET_WEIGHTS[preset], key, value)
					expect(totalWeight(next)).toBe(100)
					expect(next[key]).toBe(value)
					for (const weight of Object.values(next)) {
						expect(weight).toBeGreaterThanOrEqual(0)
						expect(weight).toBeLessThanOrEqual(60)
						expect(weight % 5).toBe(0)
					}
				}
			}
		}
	})

	it("membagi sisa sebanding dengan bobot lain", () => {
		const next = balanceWeights(BASE, "jual", 0)
		expect(next.tumbuh).toBeGreaterThan(next.margin)
		expect(next.margin).toBeGreaterThan(next.biaya)
	})

	it("membiarkan kriteria bernilai nol tetap nol selama masih ada yang menampung", () => {
		const next = balanceWeights(ONLY_TWO, "jual", 50)
		expect(next).toEqual({ jual: 50, margin: 50, tumbuh: 0, putar: 0, biaya: 0, basi: 0 })
	})

	it("menyebar ke kriteria nol bila yang lain sudah penuh", () => {
		const next = balanceWeights(ONLY_TWO, "jual", 0)
		expect(next.margin).toBe(60)
		expect(totalWeight(next)).toBe(100)
	})

	it("membagi rata bila semua kriteria lain nol", () => {
		const next = balanceWeights(LOPSIDED, "jual", 75)
		expect(next).toEqual({ jual: 75, margin: 5, tumbuh: 5, putar: 5, biaya: 5, basi: 5 })
	})

	it("tetap 100 untuk bobot tersimpan yang bukan kelipatan 5", () => {
		const odd = toWeightMap({ jual: 33, margin: 33, tumbuh: 1, putar: 1, biaya: 1, basi: 31 })
		expect(totalWeight(balanceWeights(odd, "margin", 40))).toBe(100)
	})

	it("menjepit nilai di luar batas", () => {
		expect(balanceWeights(BASE, "jual", 500).jual).toBe(60)
		expect(balanceWeights(BASE, "jual", -20).jual).toBe(0)
	})

	it("tidak mengubah apa pun bila nilainya sama", () => {
		expect(balanceWeights(BASE, "jual", 35)).toBe(BASE)
	})
})

describe("bantuan bobot", () => {
	it("melebarkan batas geser hanya bila ada bobot di atas 60", () => {
		expect(sliderMax(BASE)).toBe(60)
		expect(sliderMax(LOPSIDED)).toBe(100)
	})

	it("mengisi bobot kosong dengan nol", () => {
		expect(toWeightMap({ jual: 100, margin: null })).toEqual(LOPSIDED)
	})
})

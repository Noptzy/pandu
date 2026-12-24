import { makePriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import type { PriorityItem } from "@web/routes/_authenticated/app/produksi/_apis/production.ts"
import { describe, expect, it } from "vitest"
import { describeWeights, toPriorityRow } from "../priority-view.ts"

function item(overrides: Partial<PriorityItem> = {}): PriorityItem {
	const [first] = makePriority().items
	if (!first) throw new Error("fixture kosong")
	return { ...first, ...overrides }
}

describe("toPriorityRow", () => {
	it("menulis angka gaya Indonesia dan rumus tiap kriteria", () => {
		const row = toPriorityRow(item())
		expect(row).toMatchObject({
			quantity: "40",
			unit: "gelas",
			isMade: true,
			dailySales: "38",
			isLead: true,
		})
		expect(row.contributions[0]).toMatchObject({
			label: "Rata-rata penjualan",
			formula: "1,00 × 35% = 0,350",
		})
	})

	it("menyebut tidak dibuat dan menandai peringatan masa simpan", () => {
		const note = "Stok 46 cukup 2,6 hari, masa simpan 2 hari"
		const row = toPriorityRow(item({ quantity: 0, note, rank: 3 }))
		expect(row).toMatchObject({ isMade: false, isWarning: true, isLead: false, note })
		expect(toPriorityRow(item({ note: null }))).toMatchObject({ note: "", isWarning: false })
	})

	it("menjelaskan kriteria berbobot nol tanpa membagi nol", () => {
		const contributions = [{ criterion: "jual", label: "Jual", weight: 0, contribution: 0 }]
		const row = toPriorityRow(item({ contributions, score: 7 }))
		expect(row.contributions[0]?.formula).toBe("tidak dihitung, bobot 0%")
		expect(row.fill).toBe(1)
	})

	it("menamai pilihan bobot termasuk yang tidak dikenal", () => {
		expect(describeWeights("untung")).toBe("fokus keuntungan")
		expect(describeWeights("apa-saja")).toBe("buatan sendiri")
	})
})

import { toCompareView } from "@web/components/features/area/compare-view.ts"
import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it } from "vitest"

const IDS = [11, 18, 20]

describe("toCompareView setelah satu kecamatan dikeluarkan", () => {
	it("hanya menampilkan kolom yang masih dipilih walau data lama masih memuat tiga", () => {
		const comparison = buildComparison(IDS)
		const view = toCompareView(comparison, [11, 20], "kopi", false)
		expect(view.columns.map((column) => column.id)).toEqual([11, 20])
		expect(view.columns.map((column) => column.letter)).toEqual(["A", "B"])
		for (const row of view.rows) expect(row.cells).toHaveLength(2)
	})

	it("menyembunyikan ringkasan dan penanda unggul selama data masih lama", () => {
		const comparison = buildComparison(IDS)
		const view = toCompareView(comparison, [11, 18], "kopi", false)
		expect(view.summary).toBeNull()
		expect(view.winnerId).toBeNull()
		expect(view.columns.some((column) => column.isWinner)).toBe(false)
		expect(view.rows.find((row) => row.id === "score")?.cells.some((cell) => cell.isBest)).toBe(
			false,
		)
	})

	it("tidak menandai unggul bila pemenang sudah dikeluarkan walau data dianggap baru", () => {
		const comparison = buildComparison(IDS)
		const view = toCompareView(comparison, [11, 20], "kopi", true)
		expect(view.winnerId).toBeNull()
	})

	it("menandai pemenang dan ringkasan bila data sudah sesuai pilihan", () => {
		const view = toCompareView(buildComparison(IDS), IDS, "kopi", true)
		expect(view.winnerId).toBe(18)
		expect(view.summary).not.toBeNull()
	})

	it("memberi kolom kosong bila semua kecamatan di data tidak ada di pilihan", () => {
		const view = toCompareView(buildComparison(IDS), [90, 91], "kopi")
		expect(view.columns).toEqual([])
	})
})

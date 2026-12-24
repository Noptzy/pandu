import { watchlistItem } from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { describe, expect, it } from "vitest"
import { isSaved, toWatchlistRows } from "../watchlist-view.ts"

describe("daftar incaran", () => {
	it("menyusun baris dengan jenis usaha, catatan, skor, dan warna peringkat", () => {
		expect(toWatchlistRows([watchlistItem()])).toEqual([
			expect.objectContaining({
				meta: "Kedai kopi, dekat kampus",
				score: "54",
				ramp: 3,
				removeLabel: "Hapus Coblong dari incaran",
			}),
		])
	})

	it("tidak meninggalkan pemisah saat catatan kosong", () => {
		const [blank, missing] = toWatchlistRows([
			watchlistItem({ note: "   " }),
			watchlistItem({ note: null, profile: "makan" }),
		])
		expect(blank?.meta).toBe("Kedai kopi")
		expect(missing?.meta).toBe("Warung makan")
	})

	it("membedakan simpanan menurut jenis usaha", () => {
		const items = [watchlistItem()]
		expect(isSaved(items, 11, "kopi")).toBe(true)
		expect(isSaved(items, 11, "makan")).toBe(false)
		expect(isSaved([], 11, "kopi")).toBe(false)
	})
})

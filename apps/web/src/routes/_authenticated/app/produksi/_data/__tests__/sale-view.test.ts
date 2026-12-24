import { sale } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toGateView, toSaleRow } from "../sale-view.ts"

describe("toSaleRow", () => {
	it("menandai baris ganda", () => {
		const row = toSaleRow(sale(), new Set(["sale-1"]))
		expect(row).toMatchObject({ date: "16 Des 2026", revenue: "Rp902.000", isDuplicate: true })
		expect(toSaleRow(sale(), new Set()).isDuplicate).toBe(false)
	})
})

describe("toGateView", () => {
	it("menampilkan empat baris dan menyebut sisanya", () => {
		const rows = Array.from({ length: 6 }, (_, index) => sale({ id: `s${index}` }))
		const view = toGateView(600, rows)
		expect(view.title).toBe("Hapus 600 baris penjualan ganda?")
		expect(view.rows).toHaveLength(4)
		expect(view.moreNote).toBe("dan 596 baris lain")
	})

	it("tanpa catatan sisa bila semuanya tampil", () => {
		expect(toGateView(1, [sale()]).moreNote).toBeNull()
	})
})

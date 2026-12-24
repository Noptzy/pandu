import {
	EMPTY_PRIORITY,
	NO_SALES_PRIORITY,
	PRIORITY,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { describe, expect, it } from "vitest"
import { planPrompt, toPlanCard } from "../plan-card.ts"

const [made] = PRIORITY.items
if (!made) throw new Error("data contoh kosong")

const many = (count: number, quantity: number, prefix: string) =>
	Array.from({ length: count }, (_, index) => ({
		...made,
		menuItemId: `${prefix}${index}`,
		name: `${prefix}${index}`,
		quantity,
	}))

describe("planPrompt", () => {
	it("menuntun langkah yang belum dilakukan pemilik", () => {
		expect(planPrompt(EMPTY_PRIORITY)?.to).toBe("menu")
		expect(planPrompt(NO_SALES_PRIORITY)?.to).toBe("penjualan")
		expect(planPrompt({ ...PRIORITY, totalQuantity: 0 })?.to).toBe("produksi")
		expect(planPrompt(PRIORITY)).toBeNull()
	})
})

describe("toPlanCard", () => {
	it("menulis jumlah, tanggal, dan menu yang tidak dibuat", () => {
		expect(toPlanCard(PRIORITY)).toMatchObject({
			title: "Besok buat 118 porsi, 2 menu",
			subtitle: "Jumat, 25 Desember. Dihitung dari penjualan 30 hari terakhir.",
			note: "Tidak dibuat: Dimsum Ayam",
			day: "25 Desember",
		})
	})

	it("meringkas menu yang tidak muat", () => {
		const items = [...many(8, 4, "Buat "), ...many(5, 0, "Lewati ")]
		const card = toPlanCard({ ...PRIORITY, items })
		expect(card.rows).toHaveLength(6)
		expect(card.note).toBe(
			"2 menu lagi ada di Produksi. Tidak dibuat: Lewati 0, Lewati 1, Lewati 2, dan 2 lainnya",
		)
	})

	it("tanpa catatan bila semua menu dibuat", () => {
		expect(toPlanCard({ ...PRIORITY, items: many(1, 4, "Buat ") }).note).toBe("")
	})
})

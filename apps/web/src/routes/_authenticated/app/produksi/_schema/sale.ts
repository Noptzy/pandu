import { z } from "zod"
import type { SalePayload } from "../_apis/sales.ts"
import { parseWhole, wholeBetween } from "./whole-number.ts"

const DAY = /^\d{4}-\d{2}-\d{2}$/
const EARLIEST_DAY = "2000-01-01"

export function saleSchema(today: string) {
	return z.object({
		date: z
			.string()
			.regex(DAY, "Pilih tanggal penjualan")
			.refine((day) => day <= today, "Tanggal penjualan tidak boleh di masa depan")
			.refine((day) => day >= EARLIEST_DAY, "Tanggal terlalu lama, periksa tahunnya"),
		menuItemId: z.string().min(1, "Pilih menu yang terjual"),
		quantity: wholeBetween(1, 1_000_000, "Isi jumlah terjual, minimal 1"),
		revenue: wholeBetween(0, 1_000_000_000_000, "Isi pendapatan dalam rupiah, angka saja"),
	})
}

export const SALE_FIELDS = ["date", "menuItemId", "quantity", "revenue"] as const

export type SaleFormValues = Record<(typeof SALE_FIELDS)[number], string>

export function emptySale(today: string): SaleFormValues {
	return { date: today, menuItemId: "", quantity: "", revenue: "" }
}

export function suggestedRevenue(price: number | undefined, quantity: string): string {
	const count = parseWhole(quantity)
	return price === undefined || count === null ? "" : String(price * count)
}

export function toSalePayload(values: SaleFormValues): SalePayload {
	return {
		date: values.date,
		menuItemId: values.menuItemId,
		quantity: parseWhole(values.quantity),
		revenue: parseWhole(values.revenue),
	}
}

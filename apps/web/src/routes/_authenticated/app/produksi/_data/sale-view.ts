import type { Sale } from "../_apis/sales.ts"
import { formatCount, formatRupiah, formatShortDate } from "./format.ts"

export const SALES_PAGE_SIZE = 10
const GATE_ROWS = 4

export const DUPLICATE_NOTE = "Sama persis dengan penjualan lain"

export function toSaleRow(sale: Sale, duplicateIds: ReadonlySet<string>) {
	return {
		id: sale.id,
		date: formatShortDate(sale.date),
		name: sale.productName,
		quantity: formatCount(sale.quantity),
		revenue: formatRupiah(sale.revenue),
		isDuplicate: duplicateIds.has(sale.id),
	}
}

export type SaleRowView = ReturnType<typeof toSaleRow>

export function toGateView(count: number, rows: readonly Sale[]) {
	const shown = rows.slice(0, GATE_ROWS).map((sale) => ({
		id: sale.id,
		label: `${formatShortDate(sale.date)}, ${sale.productName}`,
		value: `${formatCount(sale.quantity)} terjual`,
	}))
	const hidden = count - shown.length
	return {
		title: `Hapus ${formatCount(count)} baris penjualan ganda?`,
		rows: shown,
		moreNote: hidden > 0 ? `dan ${formatCount(hidden)} baris lain` : null,
	}
}

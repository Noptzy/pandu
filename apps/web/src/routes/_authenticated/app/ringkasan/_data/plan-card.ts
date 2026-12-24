import type { IconName } from "@web/components/ui"
import type { Priority } from "@web/routes/_authenticated/app/produksi/_apis/production.ts"
import { unitIcon } from "@web/routes/_authenticated/app/produksi/_constants/menu-options.ts"
import {
	formatCount,
	formatLongDate,
	formatRate,
} from "@web/routes/_authenticated/app/produksi/_data/format.ts"
import { PLAN_ROWS } from "../_constants/summary-copy.ts"
import type { Destination } from "./destinations.ts"

export type PlanRow = {
	readonly id: string
	readonly name: string
	readonly icon: IconName
	readonly detail: string
	readonly quantity: string
	readonly unit: string
}

export type PlanPrompt = {
	readonly title: string
	readonly text: string
	readonly action: string
	readonly to: Destination
}

export type PlanCardView = {
	readonly title: string
	readonly subtitle: string
	readonly rows: readonly PlanRow[]
	readonly note: string
	readonly day: string
}

const NAMED_SKIPS = 3

export function planPrompt(priority: Priority): PlanPrompt | null {
	if (priority.items.length === 0) {
		return {
			title: "Tambahkan menu pertamamu",
			text: "Rencana besok dihitung dari menu, stok, dan penjualanmu.",
			action: "Tambah menu",
			to: "menu",
		}
	}
	if (priority.salesRows === 0) {
		return {
			title: "Masukkan penjualan pertamamu",
			text: "Tanpa catatan penjualan, rencana besok belum bisa dihitung.",
			action: "Masukkan penjualan",
			to: "penjualan",
		}
	}
	if (priority.totalQuantity === 0) {
		return {
			title: "Besok tidak perlu membuat apa-apa",
			text: "Stok semua menu masih cukup.",
			action: "Lihat hitungannya",
			to: "produksi",
		}
	}
	return null
}

function skippedNote(names: readonly string[]): string {
	if (names.length === 0) return ""
	const rest = names.length - NAMED_SKIPS
	const shown = names.slice(0, NAMED_SKIPS).join(", ")
	return `Tidak dibuat: ${shown}${rest > 0 ? `, dan ${rest} lainnya` : ""}`
}

function dayOf(longDate: string): string {
	return longDate.split(", ").at(-1) ?? longDate
}

export function toPlanCard(priority: Priority): PlanCardView {
	const made = priority.items.filter((item) => item.quantity > 0)
	const skipped = priority.items.filter((item) => item.quantity === 0)
	const hidden = made.length - PLAN_ROWS
	const longDate = formatLongDate(priority.planDate)
	const notes = [
		hidden > 0 && `${hidden} menu lagi ada di Produksi`,
		skippedNote(skipped.map((item) => item.name)),
	]
	return {
		title: `Besok buat ${formatCount(priority.totalQuantity)} porsi, ${made.length} menu`,
		subtitle: `${longDate}. Dihitung dari penjualan ${priority.periodDays} hari terakhir.`,
		rows: made.slice(0, PLAN_ROWS).map((item) => ({
			id: item.menuItemId,
			name: item.name,
			icon: unitIcon(item.unit),
			detail: `Laku ${formatRate(item.dailySales)} per hari, sisa stok ${formatCount(item.stock)}`,
			quantity: formatCount(item.quantity),
			unit: item.unit,
		})),
		note: notes.filter(Boolean).join(". "),
		day: dayOf(longDate),
	}
}

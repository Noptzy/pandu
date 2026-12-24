import type { Approval } from "@web/libs/api"
import { newTurn, type ProductionRow, type Turn } from "../assistant-turns.ts"

export const PENDING: Approval = {
	id: "a",
	kind: "save_watchlist",
	status: "pending",
	title: "Simpan Coblong ke daftar incaran?",
	description: "Skor 54 untuk kedai kopi.",
	details: [],
	requestedAt: "2026-12-24T00:00:00Z",
}

export function turnWith(extra: Partial<Turn>): Turn {
	return { ...newTurn(1, "halo"), ...extra }
}

export function stepsOf(...titles: string[]): Turn["steps"] {
	return titles.map((title, index) => ({ id: `s${index}`, title, state: "done", detail: "" }))
}

export function answered(extra: Partial<Turn> = {}): Turn {
	return turnWith({
		running: false,
		steps: stepsOf("Mencari kecamatan"),
		answer: { text: "Beres", mode: "model" },
		...extra,
	})
}

export function mapOf(select: number | null, compare: readonly number[] = []): Turn["map"] {
	return { mode: "kopi", select, compare: [...compare] }
}

export function rowOf(changes: Partial<ProductionRow>): ProductionRow {
	return { name: "Seblak", stock: 0, dailySales: 26, quantity: 30, unit: "porsi", ...changes }
}

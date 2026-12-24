import { formatWhole } from "@web/utils/number-format.ts"
import type { ProductionRow } from "./assistant-turns.ts"

export type ProductionRowView = {
	readonly name: string
	readonly stock: string
	readonly dailySales: string
	readonly quantity: string
}

export function toProductionRows(rows: readonly ProductionRow[]): readonly ProductionRowView[] {
	return rows.map((row) => ({
		name: row.name,
		stock: formatWhole(row.stock),
		dailySales: formatWhole(row.dailySales),
		quantity: formatWhole(row.quantity),
	}))
}

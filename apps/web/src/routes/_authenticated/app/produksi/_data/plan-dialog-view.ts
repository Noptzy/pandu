import type { ReviewRow } from "@web/components/ui"
import type { Priority } from "../_apis/production.ts"

export type PlanDialogView = {
	readonly summary: string
	readonly rows: readonly ReviewRow[]
	readonly risks: readonly string[]
}

const RISK_WORDS = "masa simpan"

export function toPlanDialog(priority: Priority): PlanDialogView {
	const made = priority.items.filter((item) => item.quantity > 0)
	const skipped = priority.items.filter((item) => item.quantity === 0)
	return {
		summary: `${made.length} menu dibuat, ${skipped.length} menu tidak perlu dibuat`,
		rows: made.map((item) => ({
			id: item.menuItemId,
			label: item.name,
			value: `${item.quantity} ${item.unit}`,
		})),
		risks: skipped
			.filter((item) => item.note?.includes(RISK_WORDS))
			.map((item) => `${item.name} tidak dibuat. ${item.note}.`),
	}
}

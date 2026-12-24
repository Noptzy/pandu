import type { Approval } from "@web/libs/api"
import type { Priority } from "../_apis/production.ts"
import { formatLongDate } from "./format.ts"

type Card = Pick<Approval, "kind" | "title" | "details">

const MADE_LABEL = "Menu dibuat"

function isForDay(approval: Card, priority: Priority): boolean {
	return (
		approval.kind === "save_production_plan" &&
		approval.title.endsWith(formatLongDate(priority.planDate))
	)
}

export function isSamePlan(approval: Card, priority: Priority): boolean {
	if (!isForDay(approval, priority)) return false
	const values = new Set(approval.details.map((detail) => `${detail.label}=${detail.value}`))
	const made = priority.items.filter((item) => item.quantity > 0)
	return (
		values.has(`${MADE_LABEL}=${made.length} menu`) &&
		made.every((item) => values.has(`${item.name}=${item.quantity} ${item.unit}`))
	)
}

export function isPlanUsed(decided: readonly Approval[], priority: Priority): boolean {
	return decided.some(
		(approval) => approval.status === "approved" && isSamePlan(approval, priority),
	)
}

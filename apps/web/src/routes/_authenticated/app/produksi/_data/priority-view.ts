import type { IconName } from "@web/components/ui"
import type { PriorityItem } from "../_apis/production.ts"
import { asChoice, CHOICE_LABELS } from "../_constants/criteria.ts"
import { unitIcon } from "../_constants/menu-options.ts"
import { formatDecimal, formatRate } from "./format.ts"

const OWN_WEIGHTS = "buatan sendiri"

export type ContributionView = { key: string; label: string; formula: string }

export type PriorityRowView = {
	id: string
	rank: number
	name: string
	icon: IconName
	score: string
	fill: number
	isLead: boolean
	stock: string
	dailySales: string
	quantity: string
	unit: string
	isMade: boolean
	note: string
	isWarning: boolean
	contributions: ContributionView[]
}

function formulaOf(contribution: number, weight: number): string {
	if (weight <= 0) return "tidak dihitung, bobot 0%"
	const rating = (contribution * 100) / weight
	return `${formatDecimal(rating)} × ${weight}% = ${formatDecimal(contribution, 3)}`
}

export function describeWeights(preset: string): string {
	const choice = asChoice(preset)
	return choice === "custom" ? OWN_WEIGHTS : CHOICE_LABELS[choice].toLowerCase()
}

export function toPriorityRow(item: PriorityItem, category = ""): PriorityRowView {
	const note = item.note ?? category
	return {
		id: item.menuItemId,
		rank: item.rank,
		name: item.name,
		icon: unitIcon(item.unit),
		score: formatDecimal(item.score),
		fill: Math.min(Math.max(item.score, 0), 1),
		isLead: item.rank === 1,
		stock: formatRate(item.stock),
		dailySales: formatRate(item.dailySales),
		quantity: formatRate(item.quantity),
		unit: item.unit,
		isMade: item.quantity > 0,
		note,
		isWarning: note.includes("masa simpan"),
		contributions: item.contributions.map((entry) => ({
			key: entry.criterion,
			label: entry.label,
			formula: formulaOf(entry.contribution, entry.weight),
		})),
	}
}

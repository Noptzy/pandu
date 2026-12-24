import type { Priority, PriorityItem } from "../_apis/production.ts"
import { CRITERIA, PRESET_WEIGHTS, type WeightMap } from "../_constants/criteria.ts"
import { formatDecimal } from "./format.ts"

export type RankingRow = {
	id: string
	rank: number
	name: string
	score: string
	fill: number
	isLead: boolean
	movement: string | null
	hasRisen: boolean
}

type Scored = { item: PriorityItem; score: number }

function ratingOf(item: PriorityItem, key: string): number | null {
	const entry = item.contributions.find((found) => found.criterion === key)
	return entry && entry.weight > 0 ? (entry.contribution * 100) / entry.weight : null
}

function scoreOf(item: PriorityItem, weights: WeightMap): number | null {
	let score = 0
	for (const { key } of CRITERIA) {
		if (weights[key] === 0) continue
		const rating = ratingOf(item, key)
		if (rating === null) return null
		score += (rating * weights[key]) / 100
	}
	return score
}

function compare(left: Scored, right: Scored): number {
	const unsold = Number(left.item.dailySales === 0) - Number(right.item.dailySales === 0)
	if (unsold !== 0) return unsold
	return right.score - left.score || left.item.name.localeCompare(right.item.name, "id")
}

function rankWith(items: PriorityItem[], weights: WeightMap): Scored[] | null {
	const scored: Scored[] = []
	for (const item of items) {
		const score = scoreOf(item, weights)
		if (score === null) return null
		scored.push({ item, score })
	}
	return scored.sort(compare)
}

function movementOf(before: number, after: number): string {
	const moved = before - after
	if (moved === 0) return "Tetap"
	return moved > 0 ? `Naik ${moved}` : `Turun ${-moved}`
}

export function previewRanking(priority: Priority, weights: WeightMap): RankingRow[] | null {
	const ranked = rankWith(priority.items, weights)
	if (!ranked) return null
	const baseline = rankWith(priority.items, PRESET_WEIGHTS.terlaris)
	const before = new Map(baseline?.map((entry, index) => [entry.item.menuItemId, index]))
	return ranked.map(({ item, score }, index) => {
		const previous = before.get(item.menuItemId)
		return {
			id: item.menuItemId,
			rank: index + 1,
			name: item.name,
			score: formatDecimal(score),
			fill: Math.min(Math.max(score, 0), 1),
			isLead: index === 0,
			hasRisen: previous !== undefined && previous > index,
			movement: previous === undefined ? null : movementOf(previous, index),
		}
	})
}

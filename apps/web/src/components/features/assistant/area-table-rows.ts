import { barScale, letterAt } from "@web/components/features/area"
import type { AreaComparison } from "@web/libs/api"
import { formatThousandsWords, formatWhole } from "@web/utils/number-format.ts"
import { type AnswerMode, MODE_RIVAL } from "./answer-profile.ts"

export type AreaTableRow = {
	readonly id: number
	readonly letter: string
	readonly name: string
	readonly score: string
	readonly scale: string
	readonly isLead: boolean
	readonly rivals: string
	readonly customers: string
}

type ComparedArea = AreaComparison["areas"][number]

const RIVALS: Record<AnswerMode, (area: ComparedArea) => number> = {
	kopi: (area) => area.counts.cafe,
	makan: (area) => area.counts.restaurant,
	sebaran: (area) => area.counts.total,
}

export function byRank<Area extends { rank: number }>(areas: readonly Area[]): readonly Area[] {
	return [...areas].sort((a, b) => a.rank - b.rank)
}

export function toAreaTableRows(
	comparison: AreaComparison,
	mode: AnswerMode,
): readonly AreaTableRow[] {
	return byRank(comparison.areas).map((area, index) => ({
		id: area.id,
		letter: letterAt(index),
		name: area.name,
		score: formatWhole(area.score),
		scale: barScale(area.score),
		isLead: index === 0,
		rivals: `${formatWhole(RIVALS[mode](area))} ${MODE_RIVAL[mode]}`,
		customers: formatThousandsWords(area.potentialCustomers),
	}))
}

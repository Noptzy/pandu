import {
	COMPETITOR_NOUN,
	DENSITY_CARD_COPY,
	matchesSearch,
	normalizeSearch,
} from "@web/components/features/area"
import { classOfRank, toAreaClass } from "@web/components/features/map"
import type { ScoreRamp } from "@web/components/ui"
import type { AreaSummary } from "@web/libs/api"
import { formatDecimal, formatWhole } from "@web/utils/number-format.ts"
import type { PetaMode } from "../_constants/modes.ts"

export type RankingRow = {
	readonly id: number
	readonly name: string
	readonly rank: number
	readonly ramp: ScoreRamp
	readonly value: string
	readonly caption: string
	readonly label: string
}

function rankOf(summary: AreaSummary, mode: PetaMode): number {
	return mode === "sebaran" ? summary.densityRank : summary.rank
}

function captionOf(summary: AreaSummary, mode: PetaMode): string {
	if (mode === "sebaran") {
		const total = `${formatWhole(summary.counts.total)} ${DENSITY_CARD_COPY.listNoun}`
		return `${total}, ${formatDecimal(summary.areaKm2)} ${DENSITY_CARD_COPY.areaUnit}`
	}
	const count = mode === "kopi" ? summary.counts.cafe : summary.counts.restaurant
	return `${summary.verdictLabel}, ${formatWhole(count)} ${COMPETITOR_NOUN[mode]}`
}

function toRow(summary: AreaSummary, mode: PetaMode): RankingRow {
	const isDensity = mode === "sebaran"
	const value = isDensity ? summary.densityPerKm2 : summary.score
	const rank = rankOf(summary, mode)
	const caption = captionOf(summary, mode)
	const shownValue = formatWhole(value)
	return {
		id: summary.id,
		name: summary.name,
		rank,
		ramp: isDensity ? classOfRank(rank) : toAreaClass(summary.scoreClass),
		value: shownValue,
		caption,
		label: `${summary.name}, peringkat ${rank}, ${shownValue}, ${caption}`,
	}
}

export function buildRankingRows(
	summaries: readonly AreaSummary[],
	mode: PetaMode,
): readonly RankingRow[] {
	return summaries
		.map((summary) => toRow(summary, mode))
		.sort((a, b) => a.rank - b.rank || a.id - b.id)
}

export function filterRankingRows(
	rows: readonly RankingRow[],
	searchText: string,
): readonly RankingRow[] {
	const query = normalizeSearch(searchText)
	return rows.filter((row) => matchesSearch(row.name, query))
}

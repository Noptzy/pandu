import type { AreaComparison, AreaDetail } from "@web/libs/api"
import { formatThousandsWords, formatWhole, NO_VALUE } from "@web/utils/number-format.ts"
import { barScale, orderFactors } from "./card-factors.ts"
import { letterAt } from "./compare-chips.ts"
import { COMPARE_COPY } from "./compare-copy.ts"
import { removeFocusTarget } from "./focus-target.ts"
import { type MethodProfile, PROFILE_LABELS } from "./method-content.ts"

export const ROW_KIND = {
	score: "score",
	text: "text",
	factor: "factor",
} as const

export type RowKind = (typeof ROW_KIND)[keyof typeof ROW_KIND]

export type CompareColumn = {
	readonly id: number
	readonly letter: string
	readonly name: string
	readonly isWinner: boolean
	readonly removeLabel: string
	readonly removeTarget: string
}

export type CompareCell = {
	readonly id: number
	readonly text: string
	readonly scale: string | null
	readonly isBest: boolean
}

export type CompareRow = {
	readonly id: string
	readonly kind: RowKind
	readonly label: string
	readonly cells: readonly CompareCell[]
}

export type CompareSummary = { readonly lead: string; readonly rest: string }

export type CompareHeading = { readonly title: string; readonly subtitle: string }

export type CompareView = {
	readonly columns: readonly CompareColumn[]
	readonly rows: readonly CompareRow[]
	readonly summary: CompareSummary | null
	readonly winnerId: number | null
}

const WINNER_VERB = " unggul"

function inOrder(areas: readonly AreaDetail[], ids: readonly number[]): readonly AreaDetail[] {
	return areas
		.filter((area) => ids.includes(area.id))
		.sort((a, b) => ids.indexOf(a.id) - ids.indexOf(b.id))
}

function plainRow(
	id: string,
	kind: RowKind,
	label: string,
	areas: readonly AreaDetail[],
	read: (area: AreaDetail) => string,
	best: number | null = null,
): CompareRow {
	return {
		id,
		kind,
		label,
		cells: areas.map((area) => ({
			id: area.id,
			text: read(area),
			scale: null,
			isBest: best === area.id,
		})),
	}
}

function factorValue(area: AreaDetail, key: string): number | null {
	const value = area.factors.find((item) => item.key === key)?.value
	return value !== undefined && Number.isFinite(value) ? value : null
}

function factorRows(areas: readonly AreaDetail[]): readonly CompareRow[] {
	const [first] = areas
	if (!first) return []
	return orderFactors(first.factors).map((factor) => {
		const values = areas.map((area) => factorValue(area, factor.key))
		const top = Math.max(...values.filter((value) => value !== null))
		return {
			id: factor.key,
			kind: ROW_KIND.factor,
			label: factor.label,
			cells: areas.map((area, index) => {
				const value = values[index] ?? null
				if (value === null) return { id: area.id, text: NO_VALUE, scale: null, isBest: false }
				return {
					id: area.id,
					text: formatWhole(value),
					scale: barScale(value),
					isBest: value === top,
				}
			}),
		}
	})
}

export function splitSummary(summary: string, winnerName: string): CompareSummary {
	const lead = `${winnerName}${WINNER_VERB}`
	if (winnerName && summary.startsWith(lead)) return { lead, rest: summary.slice(lead.length) }
	return { lead: "", rest: summary }
}

export function compareHeading(count: number, profile: MethodProfile): CompareHeading {
	return {
		title: `${COMPARE_COPY.title} ${count} ${COMPARE_COPY.titleUnit}`,
		subtitle: `Untuk ${PROFILE_LABELS[profile]}, ${COMPARE_COPY.subtitle}`,
	}
}

export function toCompareView(
	comparison: AreaComparison,
	ids: readonly number[],
	profile: MethodProfile,
	settled = true,
): CompareView {
	const areas = inOrder(comparison.areas, ids)
	const winnerId = settled && ids.includes(comparison.winner.id) ? comparison.winner.id : null
	const isCoffee = profile === "kopi"
	return {
		columns: areas.map((area) => ({
			id: area.id,
			letter: letterAt(ids.indexOf(area.id)),
			name: area.name,
			isWinner: area.id === winnerId,
			removeLabel: `${COMPARE_COPY.remove} ${area.name}`,
			removeTarget: removeFocusTarget(area.id),
		})),
		rows: [
			plainRow(
				"score",
				ROW_KIND.score,
				COMPARE_COPY.score,
				areas,
				(a) => formatWhole(a.score),
				winnerId,
			),
			plainRow("verdict", ROW_KIND.text, COMPARE_COPY.verdict, areas, (a) => a.verdictLabel),
			...factorRows(areas),
			plainRow(
				"count",
				ROW_KIND.text,
				isCoffee ? COMPARE_COPY.cafes : COMPARE_COPY.restaurants,
				areas,
				(a) => formatWhole(isCoffee ? a.counts.cafe : a.counts.restaurant),
			),
			plainRow("customers", ROW_KIND.text, COMPARE_COPY.customers, areas, (a) =>
				formatThousandsWords(a.potentialCustomers),
			),
		],
		summary:
			settled && comparison.summary.trim()
				? splitSummary(comparison.summary, comparison.winner.name)
				: null,
		winnerId,
	}
}

import type { NoteItem } from "@web/components/features/area"
import {
	COMPETITOR_NOUN,
	DENSITY_CARD_COPY,
	type MethodProfile,
	PROFILE_LABELS,
} from "@web/components/features/area"
import type { AreaDetail, AreaSummary } from "@web/libs/api"
import {
	formatDecimal,
	formatThousandsWords,
	formatWhole,
	NO_VALUE,
} from "@web/utils/number-format.ts"
import { upperFirst } from "@web/utils/text-case.ts"

export type DensityScoreChoice = {
	readonly mode: MethodProfile
	readonly label: string
	readonly value: string
	readonly ariaLabel: string
}

export type DensityCardView = {
	readonly sentence: string
	readonly competitorLines: readonly NoteItem[]
}

function competitorLine(detail: AreaDetail, profile: MethodProfile): string {
	const certain = Math.max(0, detail.competitorsCertain)
	const extra = Math.max(0, Math.round(detail.competitors - detail.competitorsCertain))
	const base = `${formatWhole(certain)} ${COMPETITOR_NOUN[profile]} ${DENSITY_CARD_COPY.certainTail}`
	if (extra === 0) return base
	return `${base}, ${DENSITY_CARD_COPY.extraLead} ${formatWhole(extra)} ${DENSITY_CARD_COPY.extraTail}`
}

function customersLine(detail: AreaDetail): string {
	return `${DENSITY_CARD_COPY.customersLead} ${formatThousandsWords(detail.potentialCustomers)} ${DENSITY_CARD_COPY.customersTail}`
}

function sentenceOf(detail: AreaDetail): string {
	const { cafe, restaurant, snack } = detail.counts
	const counts = `${formatWhole(cafe)} kafe, ${formatWhole(restaurant)} restoran, dan ${formatWhole(snack)} kedai camilan`
	return `${counts} di wilayah seluas ${formatDecimal(detail.areaKm2)} ${DENSITY_CARD_COPY.areaUnit}.`
}

export function toDensityCardView(detail: AreaDetail, profile: MethodProfile): DensityCardView {
	return {
		sentence: sentenceOf(detail),
		competitorLines: [
			{ id: "competitor-certain", text: competitorLine(detail, profile) },
			{ id: "competitor-customers", text: customersLine(detail) },
		],
	}
}

function scoreOf(list: readonly AreaSummary[], areaId: number): string {
	const found = list.find((summary) => summary.id === areaId)
	return found ? formatWhole(found.score) : NO_VALUE
}

function scoreChoice(mode: MethodProfile, value: string): DensityScoreChoice {
	const label = upperFirst(PROFILE_LABELS[mode])
	return { mode, label, value, ariaLabel: `${label}, skor ${value}` }
}

export function toDensityScoreChoices(
	areaId: number,
	coffee: readonly AreaSummary[],
	eatery: readonly AreaSummary[],
): readonly DensityScoreChoice[] {
	return [
		scoreChoice("kopi", scoreOf(coffee, areaId)),
		scoreChoice("makan", scoreOf(eatery, areaId)),
	]
}

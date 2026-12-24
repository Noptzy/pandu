import {
	AREA_CARD_COPY,
	cleanNotes,
	confidenceNote,
	type FactorView,
	type NoteItem,
	toFactorViews,
} from "@web/components/features/area"
import type { AreaDetail } from "@web/libs/api"
import { formatThousandsWords, formatWhole } from "@web/utils/number-format.ts"

export type CardSectionView<TItem> = {
	readonly title: string
	readonly items: readonly TItem[]
}

export type AreaCardView = {
	readonly sentence: string
	readonly factors: CardSectionView<FactorView> | null
	readonly reasons: CardSectionView<NoteItem> | null
	readonly risks: CardSectionView<NoteItem> | null
}

export function toSection<TItem>(
	title: string,
	items: readonly TItem[],
): CardSectionView<TItem> | null {
	return items.length > 0 ? { title, items } : null
}

function sentenceOf(detail: AreaDetail): string {
	const cafes = formatWhole(detail.counts.cafe)
	const restaurants = formatWhole(detail.counts.restaurant)
	const customers = formatThousandsWords(detail.potentialCustomers)
	const facts = `Ada ${cafes} kafe dan ${restaurants} restoran untuk sekitar ${customers} calon pelanggan.`
	const confidence = confidenceNote(detail.confidence)
	return confidence ? `${facts} ${confidence}.` : facts
}

export function toAreaCardView(detail: AreaDetail): AreaCardView {
	return {
		sentence: sentenceOf(detail),
		factors: toSection(AREA_CARD_COPY.factorsTitle, toFactorViews(detail.factors)),
		reasons: toSection(AREA_CARD_COPY.reasonsTitle, cleanNotes(detail.reasons, "reason")),
		risks: toSection(AREA_CARD_COPY.risksTitle, cleanNotes(detail.risks, "risk")),
	}
}

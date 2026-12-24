import { confidenceNote, type MethodProfile, PROFILE_LABELS } from "@web/components/features/area"
import type { AreaDetail, AreaSummary } from "@web/libs/api"
import { formatThousandsWords, formatWhole } from "@web/utils/number-format.ts"
import { DETAIL_COPY, PROFILE_ITEMS } from "../_constants/dashboard-copy.ts"

export function profileTitle(profile: MethodProfile): string {
	return PROFILE_ITEMS.find((item) => item.id === profile)?.label ?? PROFILE_LABELS[profile]
}

export function toDetailHeader(summary: AreaSummary, total: number, profile: MethodProfile) {
	return {
		title: summary.name,
		subtitle: `${profileTitle(profile)}, ${DETAIL_COPY.rank} ${summary.rank} ${DETAIL_COPY.of} ${total}`,
		score: formatWhole(summary.score),
		unit: DETAIL_COPY.scoreUnit,
		verdict: summary.verdictLabel,
	}
}

export function toDetailSentence(detail: AreaDetail): string {
	const facts = `${formatWhole(detail.counts.cafe)} ${DETAIL_COPY.cafes} ${DETAIL_COPY.and} ${formatWhole(detail.counts.restaurant)} ${DETAIL_COPY.restaurants}, ${DETAIL_COPY.about} ${formatThousandsWords(detail.potentialCustomers)} ${DETAIL_COPY.customers}.`
	const confidence = confidenceNote(detail.confidence)
	return confidence ? `${facts} ${confidence}.` : facts
}

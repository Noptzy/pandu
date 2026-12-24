import { topAreas } from "@web/components/features/area-shapes"
import type { AreaSummary } from "@web/libs/api"
import { PROFILE_COPY } from "../_constants/profile-copy.ts"
import { CUSTOMER_COPY, SUMMARY_COPY } from "../_constants/welcome-copy.ts"
import {
	CUSTOMER_OPTIONS,
	FNB_OPTIONS,
	PRICE_OPTIONS,
	STAGE_SUMMARY,
} from "../_constants/welcome-options.ts"
import { STAGE, type WelcomeAnswers } from "../_constants/welcome-values.ts"
import { profileOf } from "./profile.ts"

export type SummaryRow = { label: string; value: string }

export type SummaryView = { rows: SummaryRow[]; note: string }

export const TOP_COUNT = 3

export function selectedArea(
	answers: WelcomeAnswers,
	areas: readonly AreaSummary[] | undefined,
): AreaSummary | null {
	if (answers.stage === STAGE.fresh || answers.areaId === null) return null
	return areas?.find((area) => area.id === answers.areaId) ?? null
}

export function customerLabels(answers: WelcomeAnswers): string[] {
	return CUSTOMER_OPTIONS.filter((option) => answers.customers.includes(option.value)).map(
		(option) => option.label,
	)
}

function summaryNote(answers: WelcomeAnswers, areas: readonly AreaSummary[] | undefined): string {
	const profile = PROFILE_COPY[profileOf(answers.fnbType)]
	const area = selectedArea(answers, areas)
	if (area) {
		const verdict = area.verdictLabel.toLowerCase()
		return `${area.name} mendapat skor ${area.score} untuk ${profile.name} (${verdict}, peringkat ${area.rank} dari ${areas?.length ?? 0}).`
	}
	const top = topAreas(areas ?? [], TOP_COUNT)
	if (top.length === 0) return ""
	const list = top.map((entry) => `${entry.name} (${entry.score})`).join(", ")
	return `Tiga area teratas untuk ${profile.name}: ${list}.`
}

export function buildSummary(
	answers: WelcomeAnswers,
	areas: readonly AreaSummary[] | undefined,
): SummaryView {
	const labels = SUMMARY_COPY.rows
	const profile = PROFILE_COPY[profileOf(answers.fnbType)]
	const area = selectedArea(answers, areas)
	const stage = answers.stage ? STAGE_SUMMARY[answers.stage] : ""
	const type = FNB_OPTIONS.find((option) => option.value === answers.fnbType)?.label ?? ""
	const price = PRICE_OPTIONS.find((option) => option.value === answers.priceRange)?.label ?? ""
	const customers = customerLabels(answers)
	const rows: SummaryRow[] = [{ label: labels.stage, value: stage }]
	if (area) rows.push({ label: labels.area, value: area.name })
	rows.push(
		{ label: labels.type, value: type },
		{ label: labels.customers, value: customers.join(", ") || CUSTOMER_COPY.noneChosen },
		{ label: labels.price, value: price },
		{ label: labels.profile, value: `${profile.title}, ${SUMMARY_COPY.profileSuffix}` },
	)
	return { rows, note: summaryNote(answers, areas) }
}

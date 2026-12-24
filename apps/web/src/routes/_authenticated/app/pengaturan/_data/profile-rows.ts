import type { ReviewRow } from "@web/components/ui"
import type { BusinessProfile } from "@web/libs/api"
import {
	CUSTOMER_COPY,
	SUMMARY_COPY,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-copy.ts"
import {
	CUSTOMER_OPTIONS,
	FNB_OPTIONS,
	PRICE_OPTIONS,
	STAGE_SUMMARY,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-options.ts"
import { parseStage } from "@web/routes/_authenticated/sambutan/_data/answer-parsers.ts"
import { UNSET_ANSWER } from "../_constants/settings-copy.ts"

function labelOf(
	options: readonly { value: string; label: string }[],
	value: string | null | undefined,
): string {
	return options.find((option) => option.value === value)?.label ?? UNSET_ANSWER
}

export function profileRows(business: BusinessProfile, areaName: string): ReviewRow[] {
	const stage = parseStage(business.stage ?? "")
	const customers = CUSTOMER_OPTIONS.filter((option) =>
		business.customers.includes(option.value),
	).map((option) => option.label)
	const labels = SUMMARY_COPY.rows
	return [
		{ label: labels.area, value: areaName },
		{ label: labels.stage, value: stage ? STAGE_SUMMARY[stage] : UNSET_ANSWER },
		{ label: labels.type, value: labelOf(FNB_OPTIONS, business.fnbType) },
		{ label: labels.customers, value: customers.join(", ") || CUSTOMER_COPY.noneChosen },
		{ label: labels.price, value: labelOf(PRICE_OPTIONS, business.priceRange) },
	]
}

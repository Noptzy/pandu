import { toFieldMessages, toUserMessage } from "@web/libs/api"
import { WELCOME_ERRORS } from "../_constants/welcome-copy.ts"
import { ANSWER_FIELD, type AnswerField, WELCOME_STEP } from "../_constants/welcome-values.ts"
import type { WelcomeErrors } from "../_stores/welcome-store.ts"

export type SubmitFailure = {
	errors: WelcomeErrors
	step: number | null
	notice: string | null
}

export const FIELD_STEP: Record<AnswerField, number> = {
	[ANSWER_FIELD.stage]: WELCOME_STEP.stage,
	[ANSWER_FIELD.areaId]: WELCOME_STEP.stage,
	[ANSWER_FIELD.fnbType]: WELCOME_STEP.type,
	[ANSWER_FIELD.customers]: WELCOME_STEP.customers,
	[ANSWER_FIELD.priceRange]: WELCOME_STEP.customers,
}

function isAnswerField(value: string): value is AnswerField {
	return Object.hasOwn(FIELD_STEP, value)
}

export function submitFailure(error: unknown): SubmitFailure {
	const entries = Object.entries(toFieldMessages(error))
	const known = entries.flatMap(([field, message]) =>
		isAnswerField(field) ? [[field, message] as const] : [],
	)
	const other = entries.find(([field]) => !isAnswerField(field))
	if (known.length === 0)
		return { errors: {}, step: null, notice: other?.[1] ?? toUserMessage(error) }
	return {
		errors: Object.fromEntries(known),
		step: Math.min(...known.map(([field]) => FIELD_STEP[field])),
		notice: other?.[1] ?? null,
	}
}

export function incompleteFailure(field: string): SubmitFailure {
	if (!isAnswerField(field)) return { errors: {}, step: null, notice: WELCOME_ERRORS.noName }
	return { errors: {}, step: FIELD_STEP[field], notice: WELCOME_ERRORS.incomplete }
}

import { ANSWER_FIELD, type AnswerField } from "../_constants/welcome-values.ts"
import { stepDefinition } from "../_data/step-definition.ts"

const FOCUS_DELAY_MS = 80

const ANSWER_SELECTORS: Record<AnswerField, string> = {
	[ANSWER_FIELD.stage]: '[name="stage"]',
	[ANSWER_FIELD.areaId]: '[data-trigger-for="areaId"]',
	[ANSWER_FIELD.fnbType]: '[name="fnbType"]',
	[ANSWER_FIELD.customers]: '[name="customers"]',
	[ANSWER_FIELD.priceRange]: '[name="priceRange"]',
}

export function focusAnswer(field: AnswerField): void {
	document.querySelector<HTMLElement>(ANSWER_SELECTORS[field])?.focus()
}

export function focusHeading(step: number): void {
	setTimeout(() => {
		document.getElementById(stepDefinition(step).headingId)?.focus()
	}, FOCUS_DELAY_MS)
}

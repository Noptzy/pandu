import type { AnswerField } from "../_constants/welcome-values.ts"

export function answerErrorId(field: AnswerField): string {
	return `err-${field}`
}

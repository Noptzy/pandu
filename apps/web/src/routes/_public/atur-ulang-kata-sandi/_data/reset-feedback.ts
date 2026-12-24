import type { ServerFeedback } from "@web/components/ui/form"
import { ApiError } from "@web/libs/api"
import { authFeedback } from "@web/libs/auth"

const TOKEN_FIELD = "token"

export type ResetFeedback =
	{ rejected: true } | { rejected: false; form: ServerFeedback; retryAfter: number | null }

export function resetFeedback(error: unknown): ResetFeedback {
	if (error instanceof ApiError && error.errors.some((issue) => issue.field === TOKEN_FIELD)) {
		return { rejected: true }
	}
	const { fields, message, retryAfter } = authFeedback(error)
	return { rejected: false, form: { fields, message }, retryAfter }
}

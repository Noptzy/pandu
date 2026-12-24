import type { ServerFeedback } from "@web/components/ui/form"
import { authFeedback } from "@web/libs/auth"

export const LOGIN_FIELDS = ["email", "password"] as const

export function toLoginFeedback(error: unknown): ServerFeedback {
	const { fields, message } = authFeedback(error)
	const { email, password, ...others } = fields
	return {
		fields: { ...(email && { email }), ...(password && { password }) },
		message: message ?? Object.values(others)[0] ?? null,
	}
}

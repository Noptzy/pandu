import type { ServerFeedback } from "@web/components/ui/form"
import { toFieldMessages, toUserMessage } from "@web/libs/api"

export function feedbackOf(error: unknown, order: readonly string[]): ServerFeedback {
	const known = Object.entries(toFieldMessages(error)).filter(([field]) => order.includes(field))
	return {
		fields: Object.fromEntries(known),
		message: known.length > 0 ? null : toUserMessage(error),
	}
}

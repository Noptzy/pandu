import type { ServerFeedback } from "@web/components/ui/form"
import { ApiError, toFieldMessages, toUserMessage, USER_MESSAGES } from "@web/libs/api"
import { BUSINESS_NAME_MESSAGES } from "@web/routes/_public/_schema/auth-messages.ts"

const UNAUTHORIZED = 401

const NAME_MESSAGES: ReadonlyMap<string, string> = new Map([
	["NAME_REQUIRED", BUSINESS_NAME_MESSAGES.required],
	["NAME_TOO_SHORT", BUSINESS_NAME_MESSAGES.tooShort],
	["NAME_TOO_LONG", BUSINESS_NAME_MESSAGES.tooLong],
	["NAME_INVALID", BUSINESS_NAME_MESSAGES.invalid],
])

export type SaveFailure = { nameError: string | null; toast: string | null }

function isSessionGone(error: unknown): boolean {
	return error instanceof ApiError && error.status === UNAUTHORIZED
}

export function saveFailure(error: unknown): SaveFailure {
	if (isSessionGone(error)) return { nameError: null, toast: null }
	const issue =
		error instanceof ApiError ? error.errors.find((entry) => entry.field === "name") : undefined
	if (!issue) return { nameError: null, toast: toUserMessage(error) }
	const nameError = NAME_MESSAGES.get(issue.code) ?? USER_MESSAGES.invalidField
	return { nameError, toast: null }
}

export function deleteFeedback(error: unknown): ServerFeedback {
	if (isSessionGone(error)) return { fields: {}, message: null }
	const { confirmName } = toFieldMessages(error)
	if (confirmName) return { fields: { confirmName }, message: null }
	return { fields: {}, message: toUserMessage(error) }
}

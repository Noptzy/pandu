import { describe, expect, it } from "vitest"
import { ApiError, type ApiErrorCode } from "../errors.ts"
import { toUserMessage, USER_MESSAGES } from "../user-message.ts"

function apiError(
	status: number,
	code: ApiErrorCode = "UNKNOWN",
	errors: { field: string | null; code: string }[] = [],
) {
	return new ApiError({ status, code, requestId: "req-1", errors })
}

describe("toUserMessage for every code of the schema", () => {
	it.each([
		["UNAUTHORIZED", USER_MESSAGES.sessionExpired],
		["FORBIDDEN", USER_MESSAGES.forbidden],
		["NOT_FOUND", USER_MESSAGES.notFound],
		["BAD_REQUEST", USER_MESSAGES.rejected],
		["VALIDATION_FAILED", USER_MESSAGES.invalid],
		["CONFLICT", USER_MESSAGES.conflict],
		["TOO_MANY_REQUESTS", USER_MESSAGES.tooManyRequests],
		["UNAVAILABLE", USER_MESSAGES.unavailable],
		["INTERNAL_ERROR", USER_MESSAGES.unavailable],
	] as const)("gives %s a friendly text on an unusual 4xx", (code, message) => {
		expect(toUserMessage(apiError(418, code))).toBe(message)
	})
})

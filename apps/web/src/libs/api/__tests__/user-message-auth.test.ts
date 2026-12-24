import { describe, expect, it } from "vitest"
import { ApiError, type ApiErrorCode } from "../errors.ts"
import { toFieldMessages, toUserMessage, USER_MESSAGES } from "../user-message.ts"

const FORBIDDEN =
	/sql|select |insert |panic|stack|exception|\.rs\b|[a-z]:\\|\/src\/|\/usr\/|\bat \w+\.\w+/i

function apiError(
	status: number,
	code: ApiErrorCode = "UNKNOWN",
	errors: { field: string | null; code: string }[] = [],
) {
	return new ApiError({ status, code, requestId: "req-1", errors })
}

describe("auth and business messages", () => {
	it("maps EMAIL_TAKEN on a 409 to the friendly sign in hint", () => {
		const error = apiError(409, "CONFLICT", [{ field: "email", code: "EMAIL_TAKEN" }])
		expect(toUserMessage(error)).toBe("Email ini sudah terdaftar. Coba masuk.")
		expect(toFieldMessages(error)).toEqual({ email: "Email ini sudah terdaftar. Coba masuk." })
	})

	it("keeps the generic conflict text for a 409 with several or no issues", () => {
		expect(toUserMessage(apiError(409, "CONFLICT"))).toBe(USER_MESSAGES.conflict)
		const many = apiError(409, "CONFLICT", [
			{ field: "email", code: "EMAIL_TAKEN" },
			{ field: "name", code: "NAME_TOO_SHORT" },
		])
		expect(toUserMessage(many)).toBe(USER_MESSAGES.conflict)
	})

	it.each([
		[1, "Terlalu sering mencoba. Coba lagi dalam 1 detik."],
		[45, "Terlalu sering mencoba. Coba lagi dalam 45 detik."],
		[60, "Terlalu sering mencoba. Coba lagi dalam 1 menit."],
		[61, "Terlalu sering mencoba. Coba lagi dalam 2 menit."],
		[900, "Terlalu sering mencoba. Coba lagi dalam 15 menit."],
	])("says how long to wait when Retry-After is %i seconds", (seconds, message) => {
		const error = new ApiError({
			status: 429,
			code: "TOO_MANY_REQUESTS",
			requestId: null,
			errors: [],
			retryAfter: seconds,
		})
		expect(toUserMessage(error)).toBe(message)
	})

	it("falls back to the plain wait text when Retry-After is missing", () => {
		expect(toUserMessage(apiError(429, "TOO_MANY_REQUESTS"))).toBe(USER_MESSAGES.tooManyRequests)
	})

	it.each([
		["NAME_REQUIRED", "Tulis namamu dulu."],
		["NAME_TOO_SHORT", "Nama minimal 2 huruf."],
		["EMAIL_INVALID", "Tulis email dengan format nama@domain.id"],
		["PASSWORD_TOO_SHORT", "Kata sandi minimal 12 karakter."],
		["BUSINESS_NAME_REQUIRED", "Tulis nama usahamu dulu."],
		["STAGE_UNKNOWN", "Pilih tahap usahamu."],
		["AREA_REQUIRED", "Pilih kecamatan lokasi usahamu."],
		["PRICE_RANGE_UNKNOWN", "Pilih kisaran harga menu."],
	])("explains %s in plain Indonesian", (code, message) => {
		const error = apiError(422, "VALIDATION_FAILED", [{ field: "body", code }])
		expect(toUserMessage(error)).toBe(message)
		expect(message).not.toMatch(FORBIDDEN)
	})

	it("maps a wrong credentials 401 to the session text and never to server text", () => {
		expect(toUserMessage(apiError(401, "UNAUTHORIZED"))).toBe(USER_MESSAGES.sessionExpired)
	})
})

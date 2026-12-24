import { ApiError, NETWORK_REASON, NetworkError, USER_MESSAGES } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { authFeedback, TOO_MANY_ATTEMPTS, WRONG_CREDENTIALS } from "../auth-feedback.ts"

function problem(
	status: number,
	code: ConstructorParameters<typeof ApiError>[0]["code"],
	errors: { field: string | null; code: string }[] = [],
	retryAfter: number | null = null,
) {
	return new ApiError({ status, code, requestId: "req", errors, retryAfter })
}

describe("authFeedback", () => {
	it("says the credentials are wrong for a 401 without leaking which part", () => {
		expect(authFeedback(problem(401, "UNAUTHORIZED"))).toEqual({
			fields: {},
			message: WRONG_CREDENTIALS,
			retryAfter: null,
		})
		expect(WRONG_CREDENTIALS).toBe("Email atau kata sandi salah. Periksa lagi lalu coba masuk.")
	})

	it("maps each 422 issue to its field and sends no general message", () => {
		const feedback = authFeedback(
			problem(422, "VALIDATION_FAILED", [
				{ field: "name", code: "NAME_TOO_SHORT" },
				{ field: "email", code: "EMAIL_INVALID" },
				{ field: "password", code: "PASSWORD_TOO_SHORT" },
				{ field: "businessName", code: "BUSINESS_NAME_REQUIRED" },
			]),
		)
		expect(feedback.message).toBeNull()
		expect(feedback.fields).toEqual({
			name: "Nama minimal 2 huruf.",
			email: "Tulis email dengan format nama@domain.id",
			password: "Kata sandi minimal 12 karakter.",
			businessName: "Tulis nama usahamu dulu.",
		})
	})

	it("maps EMAIL_TAKEN on a 409 to the email field", () => {
		expect(
			authFeedback(problem(409, "CONFLICT", [{ field: "email", code: "EMAIL_TAKEN" }])),
		).toEqual({
			fields: { email: "Email ini sudah terdaftar. Coba masuk." },
			message: null,
			retryAfter: null,
		})
	})

	it("asks the form to wait as long as the server says for a 429", () => {
		expect(authFeedback(problem(429, "TOO_MANY_REQUESTS", [], 45))).toEqual({
			fields: {},
			message: TOO_MANY_ATTEMPTS,
			retryAfter: 45,
		})
		expect(authFeedback(problem(429, "TOO_MANY_REQUESTS", [], 300)).retryAfter).toBe(300)
	})

	it("still makes the form wait for a short while when a 429 has no Retry-After", () => {
		const feedback = authFeedback(problem(429, "TOO_MANY_REQUESTS"))
		expect(feedback.message).toBe(TOO_MANY_ATTEMPTS)
		expect(feedback.retryAfter).toBe(10)
	})

	it("never puts a number in the 429 message because the button counts it down", () => {
		expect(TOO_MANY_ATTEMPTS).not.toMatch(/\d/)
	})

	it.each([500, 502, 503])("hides a %i behind the general service text", (status) => {
		expect(authFeedback(problem(status, "INTERNAL_ERROR"))).toEqual({
			fields: {},
			message: USER_MESSAGES.unavailable,
			retryAfter: null,
		})
	})

	it.each([
		new NetworkError(NETWORK_REASON.network),
		new NetworkError(NETWORK_REASON.timeout),
		new Error("connect ECONNREFUSED 10.0.0.5:5432"),
		"boom",
		null,
		undefined,
	])("hides the unknown failure %s", (error) => {
		const feedback = authFeedback(error)
		expect(feedback).toEqual({ fields: {}, message: USER_MESSAGES.unavailable, retryAfter: null })
		expect(JSON.stringify(feedback)).not.toMatch(/ECONNREFUSED|boom/)
	})

	it("falls back to a general message for a 422 without a usable field", () => {
		expect(authFeedback(problem(422, "VALIDATION_FAILED")).message).toBe(USER_MESSAGES.invalid)
	})
})

import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { WRONG_CREDENTIALS } from "@web/libs/auth"
import { describe, expect, it } from "vitest"
import { LOGIN_FIELDS, toLoginFeedback } from "../login-feedback.ts"

function problem(
	status: number,
	code: ConstructorParameters<typeof ApiError>[0]["code"],
	errors: { field: string | null; code: string }[] = [],
	retryAfter: number | null = null,
) {
	return new ApiError({ status, code, requestId: "r-1", errors, retryAfter })
}

describe("toLoginFeedback", () => {
	it("memakai pesan salah masuk untuk 401 tanpa menandai kolom", () => {
		expect(toLoginFeedback(problem(401, "UNAUTHORIZED"))).toEqual({
			fields: {},
			message: WRONG_CREDENTIALS,
		})
	})

	it("menaruh galat kata sandi di kolomnya", () => {
		const feedback = toLoginFeedback(
			problem(422, "VALIDATION_FAILED", [{ field: "password", code: "PASSWORD_REQUIRED" }]),
		)
		expect(feedback.fields).toEqual({ password: "Tulis kata sandimu dulu." })
		expect(feedback.message).toBeNull()
	})

	it("menaruh galat email di kolomnya", () => {
		const feedback = toLoginFeedback(
			problem(422, "VALIDATION_FAILED", [{ field: "email", code: "EMAIL_INVALID" }]),
		)
		expect(feedback).toEqual({
			fields: { email: "Tulis email dengan format nama@domain.id" },
			message: null,
		})
	})

	it("tidak menulis angka waktu tunggu karena tombol menghitung mundur sendiri", () => {
		const expected = "Terlalu sering mencoba. Tombolnya aktif lagi sebentar lagi."
		expect(toLoginFeedback(problem(429, "TOO_MANY_REQUESTS", [], 30)).message).toBe(expected)
		expect(toLoginFeedback(problem(429, "TOO_MANY_REQUESTS", [], 125)).message).toBe(expected)
		expect(toLoginFeedback(problem(429, "TOO_MANY_REQUESTS")).message).toBe(expected)
	})

	it("memakai pesan umum untuk 5xx dan jaringan tanpa detail teknis", () => {
		const generic = "Layanan sedang bermasalah, coba lagi sebentar."
		expect(toLoginFeedback(problem(500, "INTERNAL_ERROR")).message).toBe(generic)
		expect(toLoginFeedback(new NetworkError(NETWORK_REASON.network)).message).toBe(generic)
		expect(toLoginFeedback(new Error("boom: SELECT * FROM user")).message).toBe(generic)
	})

	it("mengenal kolom email dan kata sandi", () => {
		expect(LOGIN_FIELDS).toEqual(["email", "password"])
	})
})

import { ApiError, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { resetFeedback } from "../reset-feedback.ts"

type Issue = { field: string; code: string }

function apiError(status: number, errors: Issue[] = [], retryAfter: number | null = null) {
	return new ApiError({
		status,
		code: "VALIDATION_FAILED",
		errors,
		retryAfter,
		requestId: null,
	})
}

describe("resetFeedback", () => {
	it("menandai tautan ditolak saat server menyebut token", () => {
		const error = apiError(422, [{ field: "token", code: "RESET_TOKEN_INVALID" }])
		expect(resetFeedback(error)).toEqual({ rejected: true })
	})

	it("menaruh kesalahan kata sandi di isiannya", () => {
		const error = apiError(422, [{ field: "password", code: "PASSWORD_TOO_SHORT" }])
		expect(resetFeedback(error)).toMatchObject({
			rejected: false,
			form: { fields: { password: "Kata sandi minimal 12 karakter." } },
			retryAfter: null,
		})
	})

	it("membawa waktu tunggu dari 429", () => {
		expect(resetFeedback(apiError(429, [], 60))).toMatchObject({
			rejected: false,
			retryAfter: 60,
		})
	})

	it.each([new NetworkError("network"), apiError(500), new Error("meledak")])(
		"tidak menyalahkan tautan untuk gangguan lain: %s",
		(error) => {
			const feedback = resetFeedback(error)
			expect(feedback).toMatchObject({ rejected: false })
			expect(JSON.stringify(feedback)).not.toContain("meledak")
		},
	)
})

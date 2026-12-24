import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { splitRegisterFeedback } from "../register-feedback.ts"

function problem(
	status: number,
	code: ConstructorParameters<typeof ApiError>[0]["code"],
	errors: { field: string | null; code: string }[] = [],
	retryAfter: number | null = null,
) {
	return new ApiError({ status, code, requestId: "r-1", errors, retryAfter })
}

describe("splitRegisterFeedback", () => {
	it("mengirim galat kolom akun ke langkah akun dan mencatat kolom pertama", () => {
		const feedback = splitRegisterFeedback(
			problem(422, "VALIDATION_FAILED", [
				{ field: "password", code: "PASSWORD_TOO_SHORT" },
				{ field: "email", code: "EMAIL_INVALID" },
			]),
		)
		expect(feedback.firstAccountField).toBe("email")
		expect(Object.keys(feedback.account.fields).sort()).toEqual(["email", "password"])
		expect(feedback.business).toEqual({ fields: {}, message: null })
	})

	it("memakai 409 EMAIL_TAKEN sebagai galat kolom email", () => {
		const feedback = splitRegisterFeedback(
			problem(409, "CONFLICT", [{ field: "email", code: "EMAIL_TAKEN" }]),
		)
		expect(feedback.firstAccountField).toBe("email")
		expect(feedback.account.fields.email).toBe("Email ini sudah terdaftar. Coba masuk.")
	})

	it("menyimpan galat nama usaha di langkah usaha", () => {
		const feedback = splitRegisterFeedback(
			problem(422, "VALIDATION_FAILED", [
				{ field: "businessName", code: "BUSINESS_NAME_TOO_SHORT" },
			]),
		)
		expect(feedback.firstAccountField).toBeNull()
		expect(feedback.business.fields).toEqual({ businessName: "Nama usaha minimal 2 huruf." })
	})

	it("memisahkan galat akun dan usaha yang datang bersamaan", () => {
		const feedback = splitRegisterFeedback(
			problem(422, "VALIDATION_FAILED", [
				{ field: "name", code: "NAME_REQUIRED" },
				{ field: "businessName", code: "BUSINESS_NAME_REQUIRED" },
			]),
		)
		expect(feedback.firstAccountField).toBe("name")
		expect(feedback.business.fields).toHaveProperty("businessName")
	})

	it("memberi pesan umum untuk 429, 5xx, jaringan, dan kolom tak dikenal", () => {
		expect(splitRegisterFeedback(problem(429, "TOO_MANY_REQUESTS", [], 61)).business.message).toBe(
			"Terlalu sering mencoba. Tombolnya aktif lagi sebentar lagi.",
		)
		expect(splitRegisterFeedback(problem(500, "INTERNAL_ERROR")).business.message).toBe(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(splitRegisterFeedback(new NetworkError(NETWORK_REASON.timeout)).business.message).toBe(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		const unknown = splitRegisterFeedback(
			problem(422, "VALIDATION_FAILED", [{ field: "aneh", code: "ENTAH" }]),
		)
		expect(unknown.firstAccountField).toBeNull()
		expect(unknown.business.message).toBe("Isian ini belum benar. Periksa lagi.")
	})
})

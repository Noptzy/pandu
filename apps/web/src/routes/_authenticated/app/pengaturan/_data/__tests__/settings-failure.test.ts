import { ApiError, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { deleteFeedback, saveFailure } from "../settings-failure.ts"

function apiError(status: number, field?: string, code = "INTERNAL_ERROR") {
	const errors = field ? [{ field, code }] : []
	return new ApiError({ status, code: "VALIDATION_FAILED", errors, requestId: null })
}

describe("saveFailure", () => {
	it.each([
		["NAME_REQUIRED", "Tulis nama usahamu dulu."],
		["NAME_TOO_SHORT", "Nama usaha minimal 2 huruf."],
		["NAME_TOO_LONG", "Nama usaha terlalu panjang, paling banyak 80 karakter."],
		["NAME_INVALID", "Nama usaha berisi karakter yang tidak bisa dipakai."],
	])("menamai nama usaha, bukan nama orang, untuk %s", (code, message) => {
		expect(saveFailure(apiError(422, "name", code))).toEqual({ nameError: message, toast: null })
	})

	it("tidak menampilkan kode server yang tidak dikenal", () => {
		const failure = saveFailure(apiError(422, "name", "SOMETHING_NEW"))
		expect(failure.nameError).not.toContain("SOMETHING_NEW")
		expect(failure.nameError).toBeTruthy()
	})

	it("diam saat sesinya habis karena pengguna sudah dipindahkan", () => {
		expect(saveFailure(apiError(401))).toEqual({ nameError: null, toast: null })
	})

	it.each([
		new NetworkError("network"),
		apiError(500),
		apiError(422, "stage"),
		new Error("meledak"),
	])("memberi satu pesan umum untuk %s", (error) => {
		const failure = saveFailure(error)
		expect(failure.nameError).toBeNull()
		expect(failure.toast).toBeTruthy()
		expect(failure.toast).not.toContain("meledak")
	})
})

describe("deleteFeedback", () => {
	it("menunjuk isian saat namanya tidak sama", () => {
		expect(deleteFeedback(apiError(422, "confirmName", "CONFIRM_MISMATCH"))).toEqual({
			fields: {
				confirmName: "Nama usaha yang diketik belum sama. Ketik persis seperti nama usahamu.",
			},
			message: null,
		})
	})

	it("memberi pesan umum untuk gangguan server", () => {
		const feedback = deleteFeedback(apiError(500))
		expect(feedback.fields).toEqual({})
		expect(feedback.message).toBeTruthy()
	})

	it("diam saat sesinya habis", () => {
		expect(deleteFeedback(apiError(401))).toEqual({ fields: {}, message: null })
	})
})

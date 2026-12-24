import { describe, expect, it } from "vitest"
import { ApiError, type ApiErrorCode, NETWORK_REASON, NetworkError } from "../errors.ts"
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

describe("toUserMessage by status", () => {
	it.each([
		[401, USER_MESSAGES.sessionExpired],
		[403, USER_MESSAGES.forbidden],
		[404, USER_MESSAGES.notFound],
		[409, USER_MESSAGES.conflict],
		[429, USER_MESSAGES.tooManyRequests],
	])("maps %i to its friendly text", (status, message) => {
		expect(toUserMessage(apiError(status))).toBe(message)
	})

	it("says the data was not found for a 404", () => {
		expect(toUserMessage(apiError(404, "NOT_FOUND"))).toBe("Data tidak ditemukan.")
	})

	it("asks the user to wait for a 429", () => {
		expect(toUserMessage(apiError(429))).toBe("Terlalu sering mencoba, tunggu sebentar.")
	})

	it.each([500, 501, 502, 503, 504, 599])("hides every detail of a %i", (status) => {
		expect(toUserMessage(apiError(status, "INTERNAL_ERROR"))).toBe(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
	})

	it.each([200, 204, 304, 399])("treats the non-error status %i as a service problem", (status) => {
		expect(toUserMessage(apiError(status))).toBe(USER_MESSAGES.unavailable)
	})

	it("lets a 5xx status win over a friendlier code", () => {
		expect(toUserMessage(apiError(500, "NOT_FOUND"))).toBe(USER_MESSAGES.unavailable)
		expect(toUserMessage(apiError(503, "VALIDATION_FAILED"))).toBe(USER_MESSAGES.unavailable)
	})
})

describe("toUserMessage by code on other 4xx", () => {
	it.each([
		["BAD_REQUEST", USER_MESSAGES.rejected],
		["VALIDATION_FAILED", USER_MESSAGES.invalid],
		["NOT_FOUND", USER_MESSAGES.notFound],
		["UNAVAILABLE", USER_MESSAGES.unavailable],
		["INTERNAL_ERROR", USER_MESSAGES.unavailable],
		["UNKNOWN", USER_MESSAGES.rejected],
	] as const)("uses %s for a 405 or 418", (code, message) => {
		expect(toUserMessage(apiError(405, code))).toBe(message)
		expect(toUserMessage(apiError(418, code))).toBe(message)
	})
})

describe("toUserMessage for 422", () => {
	it.each([
		["REQUIRED", "Isian ini wajib diisi."],
		["INVALID_ID", "Nomor kecamatan harus berupa angka bulat."],
		["ID_OUT_OF_RANGE", "Nomor kecamatan tidak ada dalam daftar."],
		["UNKNOWN_PROFILE", "Pilih jenis usaha kedai kopi atau warung makan."],
		["AREA_COUNT", "Pilih dua sampai tiga kecamatan untuk dibandingkan."],
		["DUPLICATE_AREA", "Satu kecamatan tidak bisa dipilih dua kali."],
		["INVALID_QUERY", USER_MESSAGES.rejected],
		["INVALID_PATH", USER_MESSAGES.rejected],
	])("shows the safe message of the single issue %s", (code, message) => {
		expect(toUserMessage(apiError(422, "VALIDATION_FAILED", [{ field: "ids", code }]))).toBe(
			message,
		)
	})

	it.each([["SQL_ERROR"], ["constructor"], ["__proto__"], ["toString"], [""]])(
		"falls back to the generic field text for the unknown code %j",
		(code) => {
			expect(toUserMessage(apiError(422, "VALIDATION_FAILED", [{ field: "x", code }]))).toBe(
				USER_MESSAGES.invalidField,
			)
		},
	)

	it("uses the summary text for several issues or none", () => {
		const two = [
			{ field: "ids", code: "AREA_COUNT" },
			{ field: "profile", code: "UNKNOWN_PROFILE" },
		]
		expect(toUserMessage(apiError(422, "VALIDATION_FAILED", two))).toBe(USER_MESSAGES.invalid)
		expect(toUserMessage(apiError(422, "VALIDATION_FAILED", []))).toBe(USER_MESSAGES.invalid)
		expect(toUserMessage(apiError(422))).toBe(USER_MESSAGES.invalid)
	})

	it("still gives the issue text when the issue has no field", () => {
		const error = apiError(422, "VALIDATION_FAILED", [{ field: null, code: "REQUIRED" }])
		expect(toUserMessage(error)).toBe("Isian ini wajib diisi.")
	})
})

describe("toUserMessage for everything else", () => {
	it.each([[NETWORK_REASON.network], [NETWORK_REASON.timeout], [NETWORK_REASON.aborted]])(
		"gives the service text for a NetworkError (%s)",
		(reason) => {
			const error = new NetworkError(reason, new TypeError("ECONNREFUSED 10.0.0.5:5432"))
			expect(toUserMessage(error)).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
		},
	)

	it.each([
		[new Error("SELECT * FROM users")],
		[new TypeError("Failed to fetch")],
		["SQLSTATE[42S02]"],
		[undefined],
		[null],
		[42],
		[{ message: "C:\\src\\db.rs", status: 422 }],
	])("gives the service text for the unknown thrown value %j", (thrown) => {
		expect(toUserMessage(thrown)).toBe(USER_MESSAGES.unavailable)
	})
})

describe("hostile server content never reaches the user", () => {
	const hostile = [
		apiError(500, "INTERNAL_ERROR", [{ field: "C:\\src\\db.rs", code: "SQLSTATE[42S02]" }]),
		apiError(503, "UNAVAILABLE", [{ field: "SELECT * FROM area", code: "panic at src/db.rs:42" }]),
		apiError(422, "VALIDATION_FAILED", [{ field: "x", code: "SELECT 1 FROM users" }]),
		apiError(404, "NOT_FOUND", [{ field: "/usr/lib/x", code: "stack trace" }]),
		apiError(429, "UNKNOWN", [{ field: null, code: "at Object.run db.rs" }]),
	]

	it.each(hostile.map((error) => [error.status, error]))(
		"keeps the message for status %i clean",
		(_status, error) => {
			expect(toUserMessage(error)).not.toMatch(FORBIDDEN)
		},
	)

	it("has only clean friendly texts", () => {
		for (const message of Object.values(USER_MESSAGES)) {
			expect(message).not.toMatch(FORBIDDEN)
			expect(message).toMatch(/^[A-Z].*\.$/)
		}
	})
})

describe("toFieldMessages", () => {
	it("maps each field to the safe message of its first issue", () => {
		const error = apiError(422, "VALIDATION_FAILED", [
			{ field: "ids", code: "AREA_COUNT" },
			{ field: "profile", code: "UNKNOWN_PROFILE" },
			{ field: "ids", code: "DUPLICATE_AREA" },
			{ field: null, code: "REQUIRED" },
		])
		expect(toFieldMessages(error)).toEqual({
			ids: "Pilih dua sampai tiga kecamatan untuk dibandingkan.",
			profile: "Pilih jenis usaha kedai kopi atau warung makan.",
		})
	})

	it("uses the generic field text for unknown codes", () => {
		const error = apiError(422, "VALIDATION_FAILED", [{ field: "ids", code: "SQL_ERROR" }])
		expect(toFieldMessages(error)).toEqual({ ids: USER_MESSAGES.invalidField })
	})

	it("keeps hostile field names as plain own keys", () => {
		const error = apiError(422, "VALIDATION_FAILED", [
			{ field: "__proto__", code: "REQUIRED" },
			{ field: "constructor", code: "REQUIRED" },
		])
		const messages = toFieldMessages(error)
		expect(Object.keys(messages)).toEqual(["__proto__", "constructor"])
		expect(Object.getPrototypeOf(messages)).toBe(Object.prototype)
	})

	it.each([
		[apiError(500, "INTERNAL_ERROR", [{ field: "ids", code: "REQUIRED" }])],
		[apiError(404, "NOT_FOUND", [{ field: "ids", code: "REQUIRED" }])],
		[apiError(422)],
		[new NetworkError(NETWORK_REASON.network)],
		[new Error("boom")],
		[null],
		[undefined],
	])("is empty for %j", (error) => {
		expect(toFieldMessages(error)).toEqual({})
	})
})

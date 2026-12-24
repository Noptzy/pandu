import { describe, expect, it } from "vitest"
import {
	ApiError,
	type ErrorCode,
	isErrorCode,
	malformedResponseError,
	NETWORK_REASON,
	NetworkError,
	UNKNOWN_CODE,
} from "../errors.ts"

describe("ApiError", () => {
	it("carries status, code, request id and field issues", () => {
		const error = new ApiError({
			status: 422,
			code: "VALIDATION_FAILED",
			requestId: "req-9",
			errors: [{ field: "ids", code: "AREA_COUNT" }],
		})
		expect(error).toBeInstanceOf(Error)
		expect(error.name).toBe("ApiError")
		expect(error.status).toBe(422)
		expect(error.code).toBe("VALIDATION_FAILED")
		expect(error.requestId).toBe("req-9")
		expect(error.errors).toEqual([{ field: "ids", code: "AREA_COUNT" }])
	})

	it("never puts server text or the status into its message", () => {
		const error = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "SQLSTATE-42S02",
			errors: [{ field: "C:\\src\\db.rs", code: "SQL_ERROR" }],
		})
		expect(error.message).toBe("Permintaan ke layanan gagal.")
		expect(error.message).not.toMatch(/500|sql|db\.rs/i)
	})
})

describe("NetworkError", () => {
	it("carries the reason and the original cause without echoing it", () => {
		const cause = new TypeError("connect ECONNREFUSED 10.0.0.5:5432")
		const error = new NetworkError(NETWORK_REASON.network, cause)
		expect(error).toBeInstanceOf(Error)
		expect(error.name).toBe("NetworkError")
		expect(error.reason).toBe("network")
		expect(error.cause).toBe(cause)
		expect(error.message).toBe("Layanan tidak terjangkau.")
		expect(error.message).not.toContain("ECONNREFUSED")
	})

	it("works without a cause", () => {
		const error = new NetworkError(NETWORK_REASON.timeout)
		expect(error.reason).toBe("timeout")
		expect(error.cause).toBeUndefined()
	})

	it("is not an ApiError", () => {
		expect(new NetworkError(NETWORK_REASON.aborted)).not.toBeInstanceOf(ApiError)
	})
})

describe("isErrorCode", () => {
	it.each(["NOT_FOUND", "BAD_REQUEST", "VALIDATION_FAILED", "UNAVAILABLE", "INTERNAL_ERROR"])(
		"accepts %s",
		(code) => {
			expect(isErrorCode(code)).toBe(true)
		},
	)

	it.each([
		"not_found",
		"NOT_FOUND ",
		"RATE_LIMITED",
		"UNKNOWN",
		"",
		"constructor",
		"__proto__",
		"toString",
		"hasOwnProperty",
	])("rejects the string %j", (code) => {
		expect(isErrorCode(code)).toBe(false)
	})

	it.each([[undefined], [null], [404], [{}], [["NOT_FOUND"]], [true]])(
		"rejects the non-string %j",
		(value) => {
			expect(isErrorCode(value)).toBe(false)
		},
	)
})

describe("malformedResponseError", () => {
	it("defaults to a 200 with the unknown code and no details", () => {
		expect(malformedResponseError()).toMatchObject({
			status: 200,
			code: UNKNOWN_CODE,
			requestId: null,
			errors: [],
		})
	})

	it("keeps the status it is given", () => {
		expect(malformedResponseError(201).status).toBe(201)
	})
})

describe("ApiError retryAfter", () => {
	it("defaults to null and keeps a given number of seconds", () => {
		const plain = new ApiError({
			status: 429,
			code: "TOO_MANY_REQUESTS",
			requestId: null,
			errors: [],
		})
		const waiting = new ApiError({
			status: 429,
			code: "TOO_MANY_REQUESTS",
			requestId: null,
			errors: [],
			retryAfter: 60,
		})
		expect(plain.retryAfter).toBeNull()
		expect(waiting.retryAfter).toBe(60)
	})
})

describe("isErrorCode for the auth codes", () => {
	it.each(["UNAUTHORIZED", "FORBIDDEN", "CONFLICT", "TOO_MANY_REQUESTS"])("knows %s", (code) => {
		expect(isErrorCode(code)).toBe(true)
	})

	it.each(["unauthorized", "EMAIL_TAKEN", "", "__proto__", "toString"])("rejects %s", (code) => {
		expect(isErrorCode(code)).toBe(false)
	})
})

const SCHEMA_CODES: Record<ErrorCode, true> = {
	UNAUTHORIZED: true,
	FORBIDDEN: true,
	NOT_FOUND: true,
	BAD_REQUEST: true,
	VALIDATION_FAILED: true,
	CONFLICT: true,
	TOO_MANY_REQUESTS: true,
	UNAVAILABLE: true,
	INTERNAL_ERROR: true,
}

describe("isErrorCode follows the generated schema", () => {
	it.each(Object.keys(SCHEMA_CODES))("knows %s", (code) => {
		expect(isErrorCode(code)).toBe(true)
	})

	it("knows exactly the nine codes of the schema", () => {
		expect(Object.keys(SCHEMA_CODES)).toHaveLength(9)
	})
})

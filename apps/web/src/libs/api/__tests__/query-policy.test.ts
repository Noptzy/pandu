import { describe, expect, it } from "vitest"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"
import { MAX_RETRIES, STALE_TIME, shouldRetry } from "../query-policy.ts"

function apiError(status: number) {
	return new ApiError({ status, code: "UNKNOWN", requestId: null, errors: [] })
}

describe("shouldRetry", () => {
	it.each([500, 502, 503, 504])("retries a %i", (status) => {
		expect(shouldRetry(0, apiError(status))).toBe(true)
	})

	it.each([200, 304, 400, 401, 403, 404, 405, 409, 422, 429])("never retries a %i", (status) => {
		expect(shouldRetry(0, apiError(status))).toBe(false)
	})

	it("retries a dropped connection but never a timeout or an abort", () => {
		expect(shouldRetry(0, new NetworkError(NETWORK_REASON.network))).toBe(true)
		expect(shouldRetry(0, new NetworkError(NETWORK_REASON.timeout))).toBe(false)
		expect(shouldRetry(0, new NetworkError(NETWORK_REASON.aborted))).toBe(false)
	})

	it("stops retrying a dropped connection after the maximum", () => {
		const dropped = new NetworkError(NETWORK_REASON.network)
		expect(shouldRetry(MAX_RETRIES - 1, dropped)).toBe(true)
		expect(shouldRetry(MAX_RETRIES, dropped)).toBe(false)
	})

	it("stops after the maximum number of retries", () => {
		expect(MAX_RETRIES).toBe(2)
		const failure = apiError(503)
		expect(shouldRetry(0, failure)).toBe(true)
		expect(shouldRetry(1, failure)).toBe(true)
		expect(shouldRetry(2, failure)).toBe(false)
		expect(shouldRetry(10, failure)).toBe(false)
	})

	it.each([[undefined], [null], ["boom"], [500], [new Error("x")], [{ status: 503 }]])(
		"does not retry the unknown value %j",
		(error) => {
			expect(shouldRetry(0, error)).toBe(false)
		},
	)
})

describe("STALE_TIME", () => {
	it("keeps the static map for a day and scores for minutes", () => {
		expect(STALE_TIME.staticMap).toBe(24 * 60 * 60 * 1000)
		expect(STALE_TIME.scores).toBe(10 * 60 * 1000)
		expect(STALE_TIME.staticMap).toBeGreaterThan(STALE_TIME.scores)
	})
})

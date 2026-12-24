import { QueryClient } from "@tanstack/react-query"
import { AREA_SUMMARIES } from "@web/test-utils/api-fixtures"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { countCalls } from "@web/test-utils/count-calls"
import { delay, HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import {
	areaDetailQueryOptions,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "../area-queries.ts"
import { REQUEST_TIMEOUT_MS } from "../client.ts"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"
import { toUserMessage } from "../user-message.ts"

setupApiServer()

function newClient() {
	return new QueryClient()
}

describe("errors and retries", () => {
	function failWith(status: number, code: string) {
		return countCalls("/api/areas", () =>
			problemResponse({ status, code, detail: "SQLSTATE 42S02" }),
		)
	}

	function load() {
		return newClient()
			.fetchQuery({ ...areaListQueryOptions("coffee"), retryDelay: 0 })
			.catch((error: unknown) => error)
	}

	it("rejects a 404 with the friendly text and asks once", async () => {
		const calls = countCalls("/api/areas/:id", () =>
			problemResponse({ status: 404, code: "NOT_FOUND", detail: "Area 99 tidak ada." }),
		)
		const failure = await newClient()
			.fetchQuery({ ...areaDetailQueryOptions(99, "coffee"), retryDelay: 0 })
			.catch((error: unknown) => error)
		expect(failure).toMatchObject({ status: 404, code: "NOT_FOUND" })
		expect(toUserMessage(failure)).toBe("Data tidak ditemukan.")
		expect(calls).toHaveLength(1)
	})

	it.each([
		[422, "VALIDATION_FAILED"],
		[429, "RATE_LIMITED"],
		[400, "BAD_REQUEST"],
	])("never repeats a %i", async (status, code) => {
		const calls = failWith(status, code)
		expect(await load()).toBeInstanceOf(ApiError)
		expect(calls).toHaveLength(1)
	})

	it("repeats a 500 twice and then hides the server text", async () => {
		const calls = failWith(500, "INTERNAL_ERROR")
		const failure = await load()
		expect(failure).toMatchObject({ status: 500 })
		expect(calls).toHaveLength(3)
		expect(toUserMessage(failure)).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(toUserMessage(failure)).not.toMatch(/sql|42S02/i)
	})

	it("recovers when a 503 is followed by a good answer", async () => {
		let attempt = 0
		apiServer.use(
			http.get("/api/areas", () => {
				attempt += 1
				if (attempt === 1) return problemResponse({ status: 503, code: "UNAVAILABLE" })
				return HttpResponse.json({ data: AREA_SUMMARIES })
			}),
		)
		const client = newClient()
		expect(await client.fetchQuery({ ...areaListQueryOptions("coffee"), retryDelay: 0 })).toEqual(
			AREA_SUMMARIES,
		)
		expect(attempt).toBe(2)
	})

	it("repeats a dropped connection and reports a NetworkError", async () => {
		let attempt = 0
		apiServer.use(
			http.get("/api/areas", () => {
				attempt += 1
				return HttpResponse.error()
			}),
		)
		const failure = await load()
		expect(failure).toBeInstanceOf(NetworkError)
		expect(failure).toMatchObject({ reason: NETWORK_REASON.network })
		expect(attempt).toBe(3)
		expect(toUserMessage(failure)).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
	})

	it("rejects a 200 with a malformed envelope once, without retrying", async () => {
		const calls = countCalls("/api/areas", () => HttpResponse.json({ rows: [] }))
		const failure = await load()
		expect(failure).toMatchObject({ status: 200, code: "UNKNOWN" })
		expect(calls).toHaveLength(1)
	})

	it.each([
		[
			"areas",
			"/api/map/areas",
			(client: QueryClient) => client.fetchQuery({ ...mapAreasQueryOptions(), retryDelay: 0 }),
		],
		[
			"points",
			"/api/map/points",
			(client: QueryClient) => client.fetchQuery({ ...mapPointsQueryOptions(), retryDelay: 0 }),
		],
	])(
		"rejects broken %s GeoJSON as a malformed response, without retrying",
		async (_name, path, load) => {
			const calls = countCalls(path, () =>
				HttpResponse.json({
					type: "FeatureCollection",
					features: [{ type: "Feature", geometry: null }],
				}),
			)
			const failure = await load(newClient()).catch((error: unknown) => error)
			expect(failure).toMatchObject({ status: 200, code: "UNKNOWN" })
			expect(toUserMessage(failure)).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
			expect(calls).toHaveLength(1)
		},
	)
})

describe("timeout tidak diulang", () => {
	afterEach(() => {
		vi.useRealTimers()
	})

	it("menyerah setelah satu kali batas waktu, bukan tiga kali", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		const calls = countCalls("/api/areas", () => HttpResponse.json({ data: [] }))
		apiServer.use(
			http.get("/api/areas", async () => {
				calls.push(new URL("http://localhost/api/areas"))
				await delay("infinite")
				return HttpResponse.json({ data: [] })
			}),
		)
		const pending = newClient()
			.fetchQuery({ ...areaListQueryOptions("coffee"), retryDelay: 0 })
			.catch((error: unknown) => error)
		await vi.advanceTimersByTimeAsync(REQUEST_TIMEOUT_MS * 4)
		const failure = await pending
		expect(failure).toBeInstanceOf(NetworkError)
		expect(failure).toMatchObject({ reason: NETWORK_REASON.timeout })
		expect(calls).toHaveLength(1)
	})
})

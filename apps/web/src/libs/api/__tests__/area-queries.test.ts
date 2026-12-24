import { QueryClient } from "@tanstack/react-query"
import {
	AREA_COMPARISON,
	AREA_SUMMARIES,
	KIARACONDONG_DETAIL,
	MAP_AREAS,
	MAP_POINTS,
} from "@web/test-utils/api-fixtures"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { countCalls } from "@web/test-utils/count-calls"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import {
	areaCompareQueryOptions,
	areaDetailQueryOptions,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "../area-queries.ts"
import { ApiError } from "../errors.ts"
import { queryKeys } from "../keys.ts"
import { STALE_TIME } from "../query-policy.ts"
import { toUserMessage } from "../user-message.ts"

setupApiServer()

function newClient() {
	return new QueryClient()
}

describe("success", () => {
	it("loads the ranking for a profile under its own key", async () => {
		const calls = countCalls("/api/areas", () => HttpResponse.json({ data: AREA_SUMMARIES }))
		const options = areaListQueryOptions("eatery")
		const client = newClient()
		expect(await client.fetchQuery(options)).toEqual(AREA_SUMMARIES)
		expect(options.queryKey).toEqual(queryKeys.areas.list("eatery"))
		expect(calls[0]?.searchParams.get("profile")).toBe("eatery")
		expect(client.getQueryData(queryKeys.areas.list("eatery"))).toEqual(AREA_SUMMARIES)
	})

	it.each([0, 15, 32767])("loads the detail of area %i by path and profile", async (id) => {
		const calls = countCalls("/api/areas/:id", () =>
			HttpResponse.json({ data: KIARACONDONG_DETAIL }),
		)
		const detail = await newClient().fetchQuery(areaDetailQueryOptions(id, "coffee"))
		expect(detail).toEqual(KIARACONDONG_DETAIL)
		expect(calls[0]?.pathname).toBe(`/api/areas/${id}`)
		expect(calls[0]?.searchParams.get("profile")).toBe("coffee")
	})

	it("sends the compared ids as one comma list in the given order", async () => {
		const calls = countCalls("/api/areas/compare", () =>
			HttpResponse.json({ data: AREA_COMPARISON }),
		)
		const comparison = await newClient().fetchQuery(areaCompareQueryOptions([15, 1, 7], "coffee"))
		expect(comparison).toEqual(AREA_COMPARISON)
		expect(calls[0]?.searchParams.get("ids")).toBe("15,1,7")
	})

	it("loads both map layers as raw GeoJSON", async () => {
		const client = newClient()
		expect(await client.fetchQuery(mapPointsQueryOptions())).toEqual(MAP_POINTS)
		expect(await client.fetchQuery(mapAreasQueryOptions())).toEqual(MAP_AREAS)
	})
})

describe("caching", () => {
	it("keeps the static map for a day and scores for minutes", () => {
		expect(mapPointsQueryOptions().staleTime).toBe(STALE_TIME.staticMap)
		expect(mapAreasQueryOptions().staleTime).toBe(STALE_TIME.staticMap)
		expect(areaListQueryOptions("coffee").staleTime).toBe(STALE_TIME.scores)
		expect(areaDetailQueryOptions(1, "coffee").staleTime).toBe(STALE_TIME.scores)
		expect(areaCompareQueryOptions([1, 2], "coffee").staleTime).toBe(STALE_TIME.scores)
	})

	it("does not ask again while the data is fresh and shares a request in flight", async () => {
		const calls = countCalls("/api/map/points", () => HttpResponse.json(MAP_POINTS))
		const client = newClient()
		await Promise.all([
			client.fetchQuery(mapPointsQueryOptions()),
			client.fetchQuery(mapPointsQueryOptions()),
		])
		await client.fetchQuery(mapPointsQueryOptions())
		expect(calls).toHaveLength(1)
	})
})

describe("empty ids", () => {
	it("carries no enabled flag, so a suspense query cannot silently ignore it", () => {
		expect(areaCompareQueryOptions([], "coffee")).not.toHaveProperty("enabled")
		expect(areaCompareQueryOptions([1, 2], "coffee")).not.toHaveProperty("enabled")
	})

	it("shows the safe field message when the server rejects empty ids", async () => {
		apiServer.use(
			http.get("/api/areas/compare", () =>
				problemResponse({
					status: 422,
					code: "VALIDATION_FAILED",
					detail: "Nomor area wajib diisi.",
					errors: [{ location: "query.ids", code: "REQUIRED", detail: "wajib" }],
				}),
			),
		)
		const failure = await newClient()
			.fetchQuery({ ...areaCompareQueryOptions([], "coffee"), retry: false })
			.catch((error: unknown) => error)
		expect(failure).toBeInstanceOf(ApiError)
		expect(toUserMessage(failure)).toBe("Isian ini wajib diisi.")
	})
})

describe("cancellation", () => {
	afterEach(() => vi.restoreAllMocks())

	it("hands the query's abort signal to the request and aborts it on cancel", async () => {
		const fetchSpy = vi.spyOn(globalThis, "fetch")
		apiServer.use(http.get("/api/areas", () => new Promise<Response>(() => undefined)))
		const client = newClient()
		const pending = client
			.fetchQuery(areaListQueryOptions("coffee"))
			.catch((error: unknown) => error)
		await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalledTimes(1))
		const signal = fetchSpy.mock.calls[0]?.[1]?.signal
		expect(signal?.aborted).toBe(false)
		await client.cancelQueries()
		await pending
		expect(signal?.aborted).toBe(true)
	})
})

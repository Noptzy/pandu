import { ApiError } from "@web/libs/api"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockServerError } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { businessQueryOptions } from "../business-query.ts"
import { authKeys } from "../keys.ts"

setupApiServer()

describe("businessQueryOptions", () => {
	it("uses the business key", () => {
		expect(businessQueryOptions().queryKey).toEqual(authKeys.business)
	})

	it("returns the business profile", async () => {
		apiServer.use(http.get("/api/business", () => HttpResponse.json({ data: SAVED_BUSINESS })))
		const client = createTestQueryClient()
		expect(await client.fetchQuery({ ...businessQueryOptions(), retry: false })).toEqual(
			SAVED_BUSINESS,
		)
	})

	it("returns the empty profile of an account that has not answered the welcome questions", async () => {
		const empty = {
			...SAVED_BUSINESS,
			stage: null,
			areaId: null,
			fnbType: null,
			customers: [],
			priceRange: null,
			onboarded: false,
		}
		apiServer.use(http.get("/api/business", () => HttpResponse.json({ data: empty })))
		const client = createTestQueryClient()
		expect((await client.fetchQuery({ ...businessQueryOptions(), retry: false })).onboarded).toBe(
			false,
		)
	})

	it("fails with an ApiError on a 500", async () => {
		mockServerError("get", "/api/business")
		const client = createTestQueryClient()
		await expect(
			client.fetchQuery({ ...businessQueryOptions(), retry: false }),
		).rejects.toBeInstanceOf(ApiError)
	})
})

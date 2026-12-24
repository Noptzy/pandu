import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { api } from "../client.ts"
import { ApiError } from "../errors.ts"

setupApiServer()

describe("api errors", () => {
	it("turns a problem+json 404 into an ApiError carrying status, code and request id", async () => {
		apiServer.use(
			http.get(
				"/api/areas/:id",
				() =>
					new HttpResponse(
						JSON.stringify({ code: "NOT_FOUND", status: 404, requestId: "req-1", detail: "x" }),
						{ status: 404, headers: { "Content-Type": "application/problem+json" } },
					),
			),
		)
		const result = await api.GET("/areas/{id}", {
			params: { path: { id: 99 }, query: { profile: "coffee" } },
		})
		expect(result.data).toBeUndefined()
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({ status: 404, code: "NOT_FOUND", requestId: "req-1" })
	})

	it("keeps the per-field issues of a 422 and drops the server text", async () => {
		apiServer.use(
			http.get(
				"/api/areas/compare",
				() =>
					new HttpResponse(
						JSON.stringify({
							code: "VALIDATION_FAILED",
							status: 422,
							detail: "SELECT * FROM area",
							errors: [
								{ location: "query.ids", code: "AREA_COUNT", detail: "SELECT 1" },
								{ location: "query.profile", code: "UNKNOWN_PROFILE", detail: "boom" },
							],
						}),
						{ status: 422, headers: { "Content-Type": "application/problem+json" } },
					),
			),
		)
		const result = await api.GET("/areas/compare", {
			params: { query: { ids: "", profile: "coffee" } },
		})
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({
			status: 422,
			code: "VALIDATION_FAILED",
			errors: [
				{ field: "ids", code: "AREA_COUNT" },
				{ field: "profile", code: "UNKNOWN_PROFILE" },
			],
		})
		expect(JSON.stringify(result.error)).not.toContain("SELECT")
		expect(result.error?.message).not.toContain("SELECT")
	})

	it("maps a 429 with an unknown code to the UNKNOWN code", async () => {
		apiServer.use(
			http.get(
				"/api/areas",
				() =>
					new HttpResponse(JSON.stringify({ code: "RATE_LIMITED", status: 429 }), {
						status: 429,
						headers: { "Content-Type": "application/problem+json", "Retry-After": "7" },
					}),
			),
		)
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.error).toMatchObject({
			status: 429,
			code: "UNKNOWN",
			requestId: null,
			errors: [],
		})
	})

	it("survives a 500 whose body is not JSON", async () => {
		apiServer.use(
			http.get(
				"/api/areas",
				() =>
					new HttpResponse("<html>panic at C:\\src\\db.rs:42 SQLSTATE 42S02</html>", {
						status: 500,
						headers: { "Content-Type": "text/html" },
					}),
			),
		)
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({
			status: 500,
			code: "UNKNOWN",
			requestId: null,
			errors: [],
		})
		expect(JSON.stringify(result.error)).not.toContain("SQLSTATE")
		expect(result.error?.message).not.toContain("SQLSTATE")
	})

	it("survives a problem+json that omits every optional member", async () => {
		apiServer.use(
			http.get(
				"/api/areas",
				() =>
					new HttpResponse(JSON.stringify({ status: 503 }), {
						status: 503,
						headers: { "Content-Type": "application/problem+json" },
					}),
			),
		)
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.error).toMatchObject({
			status: 503,
			code: "UNKNOWN",
			requestId: null,
			errors: [],
		})
	})

	it("reports broken JSON on a 200 as an ApiError instead of throwing", async () => {
		apiServer.use(
			http.get(
				"/api/areas",
				() =>
					new HttpResponse('{"data": [', {
						status: 200,
						headers: { "Content-Type": "application/json" },
					}),
			),
		)
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.data).toBeUndefined()
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({ status: 200, code: "UNKNOWN" })
	})
})

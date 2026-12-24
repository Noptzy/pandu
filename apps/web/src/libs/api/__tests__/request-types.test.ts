import { describe, expectTypeOf, it } from "vitest"
import type { ApiError, NetworkError } from "../errors.ts"
import type { ApiResult, GetArgs, GetData, GetPath } from "../request-types.ts"
import type { components } from "../schema.d.ts"

type Schemas = components["schemas"]

describe("GetPath", () => {
	it("lists exactly the GET endpoints of the contract", () => {
		expectTypeOf<GetPath>().toEqualTypeOf<
			| "/approvals"
			| "/areas"
			| "/areas/compare"
			| "/areas/{id}"
			| "/assistant/conversations"
			| "/assistant/conversations/{id}"
			| "/auth/me"
			| "/business"
			| "/health"
			| "/map/areas"
			| "/map/points"
			| "/menu"
			| "/production/plan"
			| "/production/priority"
			| "/production/weights"
			| "/readyz"
			| "/sales"
			| "/sales/duplicates"
			| "/watchlist"
		>()
	})
})

describe("GetArgs", () => {
	it("makes the options optional when no parameter is required", () => {
		expectTypeOf<GetArgs<"/health">>().toEqualTypeOf<
			[options?: { signal?: AbortSignal; timeoutMs?: number }]
		>()
		expectTypeOf<GetArgs<"/map/points">>().toEqualTypeOf<
			[options?: { signal?: AbortSignal; timeoutMs?: number }]
		>()
	})

	it("lets an optional query be left out or passed", () => {
		expectTypeOf<GetArgs<"/approvals">>().toEqualTypeOf<
			[
				options?: {
					params?: { query?: { status?: string } }
					signal?: AbortSignal
					timeoutMs?: number
				},
			]
		>()
		expectTypeOf<GetArgs<"/watchlist">>().toEqualTypeOf<
			[options?: { signal?: AbortSignal; timeoutMs?: number }]
		>()
	})

	it("requires the profile query for the list", () => {
		expectTypeOf<GetArgs<"/areas">>().toEqualTypeOf<
			[
				options: {
					params: { query: { profile: Schemas["ProfileCode"] } }
					signal?: AbortSignal
					timeoutMs?: number
				},
			]
		>()
	})

	it("requires the numeric id and the profile for one area", () => {
		expectTypeOf<GetArgs<"/areas/{id}">>().toEqualTypeOf<
			[
				options: {
					params: { query: { profile: Schemas["ProfileCode"] } } & { path: { id: number } }
					signal?: AbortSignal
					timeoutMs?: number
				},
			]
		>()
	})

	it("requires the ids string and the profile for a comparison", () => {
		expectTypeOf<GetArgs<"/areas/compare">>().toEqualTypeOf<
			[
				options: {
					params: { query: { ids: string; profile: Schemas["ProfileCode"] } }
					signal?: AbortSignal
					timeoutMs?: number
				},
			]
		>()
	})
})

describe("GetData", () => {
	it("resolves the 200 body of each endpoint from the schema", () => {
		expectTypeOf<GetData<"/areas">>().toEqualTypeOf<Schemas["AreaListEnvelope"]>()
		expectTypeOf<GetData<"/areas/{id}">>().toEqualTypeOf<Schemas["AreaDetailEnvelope"]>()
		expectTypeOf<GetData<"/areas/compare">>().toEqualTypeOf<Schemas["ComparisonEnvelope"]>()
		expectTypeOf<GetData<"/map/points">>().toEqualTypeOf<Schemas["PointFeatureCollection"]>()
		expectTypeOf<GetData<"/map/areas">>().toEqualTypeOf<Schemas["AreaFeatureCollection"]>()
		expectTypeOf<GetData<"/health">>().toEqualTypeOf<Schemas["HealthResponse"]>()
	})
})

describe("ApiResult", () => {
	it("is either data or an error, never both", () => {
		expectTypeOf<ApiResult<number>>().toEqualTypeOf<
			{ data: number; error?: undefined } | { data?: undefined; error: ApiError | NetworkError }
		>()
	})

	it("narrows to the data once the error is ruled out", () => {
		const result: ApiResult<string> = { data: "ok" }
		if (result.error) return
		expectTypeOf(result.data).toEqualTypeOf<string>()
	})
})

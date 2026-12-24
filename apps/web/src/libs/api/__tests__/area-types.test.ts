import { describe, expect, expectTypeOf, it } from "vitest"
import {
	AREA_PROFILE,
	type AreaComparison,
	type AreaDetail,
	type AreaProfile,
	type AreaSummary,
	type MapAreas,
	type MapPoints,
} from "../area-types.ts"
import type { components } from "../schema.d.ts"

type Schemas = components["schemas"]

describe("AREA_PROFILE", () => {
	it("has the two profiles the backend accepts and nothing else", () => {
		expect(Object.values(AREA_PROFILE).sort()).toEqual(["coffee", "eatery"])
		expect(Object.keys(AREA_PROFILE).sort()).toEqual(["coffee", "eatery"])
	})

	it("is frozen at the type level to the profile union", () => {
		expectTypeOf<(typeof AREA_PROFILE)[keyof typeof AREA_PROFILE]>().toEqualTypeOf<AreaProfile>()
	})
})

describe("type aliases", () => {
	it("derive from the generated schema", () => {
		expectTypeOf<AreaProfile>().toEqualTypeOf<"coffee" | "eatery">()
		expectTypeOf<AreaSummary>().toEqualTypeOf<Schemas["AreaSummaryResponse"]>()
		expectTypeOf<AreaDetail>().toEqualTypeOf<Schemas["AreaDetailResponse"]>()
		expectTypeOf<AreaComparison>().toEqualTypeOf<Schemas["ComparisonResponse"]>()
		expectTypeOf<MapPoints>().toEqualTypeOf<Schemas["PointFeatureCollection"]>()
		expectTypeOf<MapAreas>().toEqualTypeOf<Schemas["AreaFeatureCollection"]>()
	})

	it("let an area detail stand in wherever a summary is expected", () => {
		expectTypeOf<AreaDetail>().toExtend<AreaSummary>()
	})
})

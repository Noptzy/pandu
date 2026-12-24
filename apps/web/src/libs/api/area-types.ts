import type { components } from "./schema.d.ts"

type Schemas = components["schemas"]

export type AreaProfile = Schemas["ProfileCode"]
export type AreaSummary = Schemas["AreaSummaryResponse"]
export type AreaDetail = Schemas["AreaDetailResponse"]
export type AreaComparison = Schemas["ComparisonResponse"]
export type AreaFactor = Schemas["FactorResponse"]
export type AreaFactorKey = Schemas["FactorName"]
export type AreaVerdict = Schemas["VerdictCode"]
export type AreaCounts = Schemas["FnbCountsResponse"]
export type MapPoints = Schemas["PointFeatureCollection"]
export type MapPoint = Schemas["PointFeature"]
export type MapAreas = Schemas["AreaFeatureCollection"]
export type MapAreaFeature = Schemas["AreaFeature"]

export const AREA_PROFILE = {
	coffee: "coffee",
	eatery: "eatery",
} as const satisfies Record<string, AreaProfile>

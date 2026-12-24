import { MAP_AREAS, MAP_POINTS } from "@web/test-utils/api-fixtures"
import { describe, expect, it } from "vitest"
import { ApiError } from "../errors.ts"
import { isMapAreas, isMapPoints, requireMapAreas, requireMapPoints } from "../map-shape.ts"

const SQUARE = [
	[
		[0, 0],
		[1, 0],
		[1, 1],
		[0, 0],
	],
]

function area(overrides: Record<string, unknown> = {}) {
	return {
		type: "Feature",
		properties: { id: 1, name: "Coblong" },
		geometry: { type: "Polygon", coordinates: SQUARE },
		...overrides,
	}
}

function areas(...features: unknown[]) {
	return { type: "FeatureCollection", features }
}

function point(overrides: Record<string, unknown> = {}) {
	return {
		type: "Feature",
		properties: { kind: "cafe", layer: "fnb", name: "Kopi" },
		geometry: { type: "Point", coordinates: [107.6, -6.9] },
		...overrides,
	}
}

function points(...features: unknown[]) {
	return { type: "FeatureCollection", features }
}

describe("isMapAreas", () => {
	it("accepts the real fixture, an empty collection and a multipolygon", () => {
		expect(isMapAreas(MAP_AREAS)).toBe(true)
		expect(isMapAreas(areas())).toBe(true)
		const multi = area({ geometry: { type: "MultiPolygon", coordinates: [SQUARE, SQUARE] } })
		expect(isMapAreas(areas(multi))).toBe(true)
	})

	it.each([
		["null", null],
		["a list", []],
		["text", "FeatureCollection"],
		["the wrong type", { type: "Feature", features: [] }],
		["no features", { type: "FeatureCollection" }],
		["features that are not a list", { type: "FeatureCollection", features: {} }],
	])("rejects %s", (_name, body) => {
		expect(isMapAreas(body)).toBe(false)
	})

	it.each([
		["a null feature", null],
		["no properties", area({ properties: null })],
		["a text id", area({ properties: { id: "1", name: "x" } })],
		["a fractional id", area({ properties: { id: 1.5, name: "x" } })],
		["a numeric name", area({ properties: { id: 1, name: 5 } })],
		["no geometry", area({ geometry: null })],
		["an unknown geometry type", area({ geometry: { type: "Point", coordinates: [1, 2] } })],
		["a polygon without coordinates", area({ geometry: { type: "Polygon" } })],
		["a ring that is not a list", area({ geometry: { type: "Polygon", coordinates: [5] } })],
		[
			"a coordinate with NaN",
			area({ geometry: { type: "Polygon", coordinates: [[[Number.NaN, 1]]] } }),
		],
		["a one-number coordinate", area({ geometry: { type: "Polygon", coordinates: [[[1]]] } })],
		["a text coordinate", area({ geometry: { type: "Polygon", coordinates: [[["1", "2"]]] } })],
		["a multipolygon of rings", area({ geometry: { type: "MultiPolygon", coordinates: SQUARE } })],
	])("rejects a feature with %s", (_name, feature) => {
		expect(isMapAreas(areas(feature))).toBe(false)
	})

	it("rejects the whole collection when one feature among many is broken", () => {
		expect(isMapAreas(areas(area(), area(), area({ geometry: null })))).toBe(false)
	})
})

describe("isMapPoints", () => {
	it("accepts the real fixture and an empty collection", () => {
		expect(isMapPoints(MAP_POINTS)).toBe(true)
		expect(isMapPoints(points())).toBe(true)
	})

	it.each([
		["a null feature", null],
		["no properties", point({ properties: null })],
		["no geometry", point({ geometry: null })],
		["a polygon geometry", point({ geometry: { type: "Polygon", coordinates: SQUARE } })],
		["a missing coordinate", point({ geometry: { type: "Point", coordinates: [1] } })],
		[
			"an infinite coordinate",
			point({ geometry: { type: "Point", coordinates: [1, Number.POSITIVE_INFINITY] } }),
		],
	])("rejects a feature with %s", (_name, feature) => {
		expect(isMapPoints(points(feature))).toBe(false)
	})

	it("does not judge the kind, so a new kind never breaks the page", () => {
		const unknown = point({ properties: { kind: "helipad", layer: "other", name: null } })
		expect(isMapPoints(points(unknown))).toBe(true)
	})

	it("handles ten thousand points", () => {
		const many = points(...Array.from({ length: 10_000 }, () => point()))
		expect(isMapPoints(many)).toBe(true)
	})
})

describe("require", () => {
	it("returns the very same body when it is valid", () => {
		expect(requireMapAreas(MAP_AREAS)).toBe(MAP_AREAS)
		expect(requireMapPoints(MAP_POINTS)).toBe(MAP_POINTS)
	})

	it("throws a malformed-response ApiError instead of a TypeError", () => {
		for (const run of [() => requireMapAreas({ features: 1 }), () => requireMapPoints(null)]) {
			expect(run).toThrow(ApiError)
			expect(run).toThrow(expect.objectContaining({ status: 200, code: "UNKNOWN" }))
		}
	})
})

import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { describe, expect, it } from "vitest"
import { indexAreas, largestOuterRing } from "../map-geometry.ts"
import type { AreaCollection, Position } from "../map-types.ts"
import { ringContains } from "./ring-contains.ts"

describe("data 30 kecamatan", () => {
	const path = resolve(process.cwd(), "../api/crates/bootstrap/seed/areas.geojson")
	const areas = JSON.parse(readFileSync(path, "utf8")) as AreaCollection
	const spots = indexAreas(areas)

	it("mengindeks seluruh 30 kecamatan", () => {
		expect(spots.size).toBe(30)
	})

	it("menaruh titik tengah di dalam poligonnya masing-masing", () => {
		for (const feature of areas.features) {
			const spot = spots.get(feature.properties.id)
			const ring = largestOuterRing(feature.geometry)
			expect(spot, feature.properties.name).toBeDefined()
			expect(
				ringContains(ring as Position[], (spot as { center: Position }).center),
				feature.properties.name,
			).toBe(true)
		}
	})

	it("menaruh titik tengah di dalam kotak batas", () => {
		for (const spot of spots.values()) {
			const [west, south, east, north] = spot.bounds
			expect(spot.center[0]).toBeGreaterThan(west)
			expect(spot.center[0]).toBeLessThan(east)
			expect(spot.center[1]).toBeGreaterThan(south)
			expect(spot.center[1]).toBeLessThan(north)
		}
	})
})

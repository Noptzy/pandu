import type { AreaCollection } from "@web/components/features/map/map-types.ts"
import { MAP_AREAS } from "@web/test-utils/api-fixtures.ts"

function square(west: number, south: number): [number, number][] {
	return [
		[west, south],
		[west + 0.1, south],
		[west + 0.1, south + 0.1],
		[west, south + 0.1],
		[west, south],
	]
}

export const SAMPLE_AREA_COUNT = MAP_AREAS.features.length

export const TWO_AREAS: AreaCollection = {
	type: "FeatureCollection",
	features: [
		{
			type: "Feature",
			properties: { id: 15, name: "Kiaracondong" },
			geometry: { type: "Polygon", coordinates: [square(107.6, -6.95)] },
		},
		{
			type: "Feature",
			properties: { id: 1, name: "Coblong" },
			geometry: {
				type: "MultiPolygon",
				coordinates: [[square(107.7, -6.95)], [square(107.9, -6.95)]],
			},
		},
	],
}

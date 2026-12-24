import type { GeoJSONSource, Map as MapLibreMap } from "maplibre-gl"
import { AREA_MODES, type AreaCollection, type AreaSpot, type MapData } from "./map-types.ts"

export const SOURCE_ID = {
	areas: "areas",
	fnb: "fnb",
	pullers: "pullers",
	labels: "area-labels",
} as const

export type SourceData = MapData & { spots: ReadonlyMap<number, AreaSpot> }

export function areaSourceData(areas: AreaCollection, metrics: MapData["metrics"]) {
	return {
		...areas,
		features: areas.features.map((feature) => {
			const levels = Object.fromEntries(
				AREA_MODES.map((mode) => [mode, metrics[mode][feature.properties.id]?.level ?? 0]),
			)
			return { ...feature, properties: { ...feature.properties, ...levels } }
		}),
	}
}

export function labelSourceData(spots: ReadonlyMap<number, AreaSpot>) {
	return {
		type: "FeatureCollection" as const,
		features: [...spots.values()].map((spot) => ({
			type: "Feature" as const,
			properties: { name: spot.name },
			geometry: { type: "Point" as const, coordinates: spot.center },
		})),
	}
}

export function addDataSources(map: MapLibreMap, data: SourceData): void {
	map.addSource(SOURCE_ID.areas, {
		type: "geojson",
		data: areaSourceData(data.areas, data.metrics),
	})
	map.addSource(SOURCE_ID.fnb, { type: "geojson", data: data.fnb })
	map.addSource(SOURCE_ID.pullers, { type: "geojson", data: data.pullers })
	if (map.getStyle().glyphs) {
		map.addSource(SOURCE_ID.labels, { type: "geojson", data: labelSourceData(data.spots) })
	}
}

export function refreshDataSources(map: MapLibreMap, data: SourceData): void {
	map.getSource<GeoJSONSource>(SOURCE_ID.areas)?.setData(areaSourceData(data.areas, data.metrics))
	map.getSource<GeoJSONSource>(SOURCE_ID.fnb)?.setData(data.fnb)
	map.getSource<GeoJSONSource>(SOURCE_ID.pullers)?.setData(data.pullers)
	map.getSource<GeoJSONSource>(SOURCE_ID.labels)?.setData(labelSourceData(data.spots))
}

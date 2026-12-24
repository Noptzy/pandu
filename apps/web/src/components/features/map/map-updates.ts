import type { Map as MapLibreMap } from "maplibre-gl"
import { areaIdFilter, fillColor, fnbFilter, LAYER_ID, pullerFilter } from "./map-layers.ts"
import type { MapTokens } from "./map-styles.ts"
import type { AreaMode, MapLayerState } from "./map-types.ts"

function idsOf(id: number | null): number[] {
	return id === null ? [] : [id]
}

export function applyHover(map: MapLibreMap, id: number | null): void {
	if (map.getLayer(LAYER_ID.hover)) map.setFilter(LAYER_ID.hover, areaIdFilter(idsOf(id)))
}

export function applySelection(map: MapLibreMap, id: number | null): void {
	if (!map.getLayer(LAYER_ID.select)) return
	map.setFilter(LAYER_ID.select, areaIdFilter(idsOf(id)))
	map.setFilter(LAYER_ID.selectCase, areaIdFilter(idsOf(id)))
}

export function applyMarks(map: MapLibreMap, ids: readonly number[]): void {
	if (map.getLayer(LAYER_ID.mark)) map.setFilter(LAYER_ID.mark, areaIdFilter(ids))
}

export function applyLayerFilters(map: MapLibreMap, layers: MapLayerState): void {
	if (!map.getLayer(LAYER_ID.fnb)) return
	map.setFilter(LAYER_ID.fnb, fnbFilter(layers))
	map.setFilter(LAYER_ID.pullers, pullerFilter(layers))
}

export function applyMode(map: MapLibreMap, mode: AreaMode, tokens: MapTokens): void {
	if (map.getLayer(LAYER_ID.fill)) {
		map.setPaintProperty(LAYER_ID.fill, "fill-color", fillColor(mode, tokens))
	}
}

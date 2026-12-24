import type { FilterSpecification } from "maplibre-gl"
import { indexAreas } from "../map-geometry.ts"
import type { LayerContext } from "../map-layers.ts"
import { readMapTokens } from "../map-styles.ts"
import { DEFAULT_LAYERS, type MapLayerState } from "../map-types.ts"
import type { FakeMap } from "./fake-maplibre.ts"
import { areas, fnb, metrics, pullers } from "./map-fixtures.ts"

export const tokens = readMapTokens((name) => `v${name}`)

export function context(overrides: Partial<LayerContext> = {}): LayerContext {
	return {
		data: { areas, metrics, fnb, pullers, spots: indexAreas(areas) },
		tokens,
		mode: "kopi",
		layers: DEFAULT_LAYERS,
		selected: null,
		letters: [],
		...overrides,
	}
}

type LayerShape = {
	paint: Record<string, unknown>
	filter?: unknown
	minzoom?: number
}

export function layerOf(map: FakeMap, id: string): LayerShape {
	return map.layers.get(id) as LayerShape
}

export function layersWith(overrides: Partial<MapLayerState>): MapLayerState {
	return { ...DEFAULT_LAYERS, ...overrides }
}

export function haystack(filter: FilterSpecification): unknown {
	return (filter as unknown[])[2]
}

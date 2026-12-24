import type {
	ExpressionSpecification,
	FilterSpecification,
	LayerSpecification,
	LineLayerSpecification,
	Map as MapLibreMap,
} from "maplibre-gl"
import { addDataSources, SOURCE_ID, type SourceData } from "./map-sources.ts"
import type { MapTokens } from "./map-styles.ts"
import type { AreaMode, MapLayerState } from "./map-types.ts"

export const LAYER_ID = {
	fill: "area-fill",
	hover: "area-hover",
	mark: "area-mark",
	selectCase: "area-select-case",
	select: "area-select",
	pullers: "pullers",
	fnb: "fnb",
	label: "area-label",
} as const

const FNB_NAMES = { kafe: "cafe", resto: "restaurant", kudapan: "snack" }
const PULLER_NAMES = { kampus: "campus", kantor: "office", mal: "mall", sekolah: "school" }
const NO_AREA = -1
const NO_NAME = ""

export type LayerContext = {
	data: SourceData
	tokens: MapTokens
	mode: AreaMode
	layers: MapLayerState
	selected: number | null
	letters: readonly number[]
}

export function fillColor(mode: AreaMode, tokens: MapTokens): ExpressionSpecification {
	const [s0, s1, s2, s3, s4] = tokens.scores
	return ["match", ["get", mode], 0, s0, 1, s1, 2, s2, 3, s3, s4]
}

export function areaIdFilter(ids: readonly number[]): FilterSpecification {
	return ["in", ["get", "id"], ["literal", ids.length > 0 ? [...ids] : [NO_AREA]]]
}

function enabledNames(names: Record<string, string>, layers: MapLayerState): string[] {
	const enabled = Object.entries(names)
		.filter(([key]) => layers[key as keyof MapLayerState])
		.map(([, name]) => name)
	return enabled.length > 0 ? enabled : [NO_NAME]
}

export function fnbFilter(layers: MapLayerState): FilterSpecification {
	return ["in", ["get", "category"], ["literal", enabledNames(FNB_NAMES, layers)]]
}

export function pullerFilter(layers: MapLayerState): FilterSpecification {
	return ["in", ["get", "kind"], ["literal", enabledNames(PULLER_NAMES, layers)]]
}

function outline(
	id: string,
	filter: FilterSpecification | null,
	paint: LineLayerSpecification["paint"],
): LayerSpecification {
	const base = { id, type: "line", source: SOURCE_ID.areas, paint } as const
	return filter ? { ...base, filter } : base
}

function polygonLayers(context: LayerContext): LayerSpecification[] {
	const { tokens } = context
	return [
		{
			id: LAYER_ID.fill,
			type: "fill",
			source: SOURCE_ID.areas,
			paint: {
				"fill-color": fillColor(context.mode, tokens),
				"fill-opacity": ["interpolate", ["linear"], ["zoom"], 11, 0.8, 13, 0.62, 15, 0.4, 17, 0.2],
			},
		},
	]
}

function highlightLayers(context: LayerContext): LayerSpecification[] {
	const { tokens } = context
	const selected = context.selected === null ? [] : [context.selected]
	return [
		outline(LAYER_ID.hover, areaIdFilter([]), {
			"line-color": tokens.text,
			"line-width": 1.6,
			"line-opacity": 0.75,
		}),
		outline(LAYER_ID.mark, areaIdFilter(context.letters), {
			"line-color": tokens.text,
			"line-width": 2,
			"line-dasharray": [2, 1.5],
		}),
		outline(LAYER_ID.selectCase, areaIdFilter(selected), {
			"line-color": tokens.surface,
			"line-width": 7,
			"line-opacity": 0.9,
		}),
		outline(LAYER_ID.select, areaIdFilter(selected), {
			"line-color": tokens.text,
			"line-width": 2.6,
		}),
	]
}

function categoryColor(tokens: MapTokens, line: boolean): ExpressionSpecification {
	const [cafe, resto, kudapan] = line
		? [tokens.kafeLine, tokens.restoLine, tokens.kudapanLine]
		: [tokens.kafe, tokens.resto, tokens.kudapan]
	return ["match", ["get", "category"], "cafe", cafe, "restaurant", resto, kudapan]
}

function pointLayers(context: LayerContext): LayerSpecification[] {
	const { tokens } = context
	return [
		{
			id: LAYER_ID.pullers,
			type: "circle",
			source: SOURCE_ID.pullers,
			filter: pullerFilter(context.layers),
			paint: {
				"circle-radius": ["interpolate", ["linear"], ["zoom"], 11, 3, 15, 6],
				"circle-color": "rgba(0,0,0,0)",
				"circle-stroke-color": tokens.genRing,
				"circle-stroke-width": 1.4,
			},
		},
		{
			id: LAYER_ID.fnb,
			type: "circle",
			source: SOURCE_ID.fnb,
			filter: fnbFilter(context.layers),
			paint: {
				"circle-radius": ["interpolate", ["linear"], ["zoom"], 11, 1.6, 13, 2.6, 15, 4, 17, 6],
				"circle-color": categoryColor(tokens, false),
				"circle-opacity": ["interpolate", ["linear"], ["zoom"], 11, 0.8, 13, 1],
				"circle-stroke-color": categoryColor(tokens, true),
				"circle-stroke-width": ["interpolate", ["linear"], ["zoom"], 11, 0.5, 14, 1.1],
			},
		},
	]
}

function labelLayer(tokens: MapTokens): LayerSpecification {
	return {
		id: LAYER_ID.label,
		type: "symbol",
		source: SOURCE_ID.labels,
		minzoom: 12.2,
		layout: { "text-field": ["get", "name"], "text-size": 12, "text-font": ["Noto Sans Regular"] },
		paint: {
			"text-color": tokens.text,
			"text-halo-color": tokens.surface,
			"text-halo-width": 1.4,
		},
	}
}

export function addAreaLayers(map: MapLibreMap, context: LayerContext): boolean {
	if (map.getSource(SOURCE_ID.areas)) return false
	const before = map.getStyle().layers?.find((layer) => layer.type === "symbol")?.id
	addDataSources(map, context.data)
	for (const layer of polygonLayers(context)) map.addLayer(layer, before)
	for (const layer of [...highlightLayers(context), ...pointLayers(context)]) map.addLayer(layer)
	if (map.getStyle().glyphs) map.addLayer(labelLayer(context.tokens))
	return true
}

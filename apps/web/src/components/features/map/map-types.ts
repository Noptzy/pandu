import type { ControlPosition, Map as MapLibreMap, PaddingOptions } from "maplibre-gl"

export const AREA_MODES = ["kopi", "makan", "sebaran"] as const

export const COMPARE_LETTERS = ["A", "B", "C"] as const

export type AreaMode = (typeof AREA_MODES)[number]
export type AreaClass = 0 | 1 | 2 | 3 | 4
export type Position = [number, number]
export type Bounds = [west: number, south: number, east: number, north: number]
export type MapPadding = number | PaddingOptions

export type AreaGeometry =
	| { type: "Polygon"; coordinates: Position[][] }
	| { type: "MultiPolygon"; coordinates: Position[][][] }

export type AreaFeature = {
	type: "Feature"
	properties: { id: number; name: string }
	geometry: AreaGeometry
}

export type AreaCollection = { type: "FeatureCollection"; features: AreaFeature[] }

export type FnbCategory = "cafe" | "restaurant" | "snack"
export type PullerKind = "school" | "campus" | "mall" | "office"

export type PointCollection<Properties> = {
	type: "FeatureCollection"
	features: {
		type: "Feature"
		properties: Properties
		geometry: { type: "Point"; coordinates: Position }
	}[]
}

export type FnbCollection = PointCollection<{ category: FnbCategory; name?: string | null }>
export type PullerCollection = PointCollection<{ kind: PullerKind; name?: string | null }>

export type AreaMetric = { level: AreaClass; value: number; rank: number }
export type AreaMetrics = Record<AreaMode, Record<number, AreaMetric>>

export type AreaSpot = { id: number; name: string; bounds: Bounds; center: Position }

export type MapLayerState = {
	kafe: boolean
	resto: boolean
	kudapan: boolean
	kampus: boolean
	kantor: boolean
	mal: boolean
	sekolah: boolean
}

export type LayerKey = keyof MapLayerState

export const DEFAULT_LAYERS: MapLayerState = {
	kafe: true,
	resto: true,
	kudapan: true,
	kampus: false,
	kantor: false,
	mal: false,
	sekolah: false,
}

export type MapData = {
	areas: AreaCollection
	metrics: AreaMetrics
	fnb: FnbCollection
	pullers: PullerCollection
}

export type MapHandlers = {
	onSelect?: (id: number) => void
	onHover?: (id: number | null) => void
	onFallback?: () => void
}

export type AreaMapOptions = MapData &
	MapHandlers & {
		mode: AreaMode
		layers?: Partial<MapLayerState>
		controls?: ControlPosition
		zoom?: number
		ranks?: boolean
		embeddedOn?: readonly number[]
	}

export type SelectOptions = { fly?: boolean; padding?: MapPadding }

export type AreaMapController = {
	map: MapLibreMap
	mode: (next: AreaMode) => void
	layers: (next: Partial<MapLayerState>) => void
	select: (id: number | null, options?: SelectOptions) => void
	selected: () => number | null
	hover: (id: number | null) => void
	letters: (ids: readonly number[], padding?: MapPadding) => void
	home: (padding?: MapPadding) => void
	resize: () => void
	setData: (next: MapData) => void
	destroy: () => void
}

export type AreaMapProps = AreaMapOptions & {
	className?: string
	selectedId?: number | null
	letterIds?: readonly number[]
	onReady?: (controller: AreaMapController) => void
	onFailed?: () => void
}

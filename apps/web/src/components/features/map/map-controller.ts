import "maplibre-gl/dist/maplibre-gl.css"
import "./map.css"
import {
	type FitBoundsOptions,
	Map as MapLibreMap,
	type Marker,
	NavigationControl,
	Popup,
} from "maplibre-gl"
import { cameraFor, keepPageScroll } from "./map-embed.ts"
import { bindAreaEvents } from "./map-events.ts"
import { indexAreas, toCorners, unionBounds } from "./map-geometry.ts"
import { addAreaLayers, type LayerContext } from "./map-layers.ts"
import { MAP_LOCALE } from "./map-locale.ts"
import { drawMarkers, MAX_LETTERS, markerSpecs } from "./map-markers.ts"
import { refreshDataSources } from "./map-sources.ts"
import { watchStyle } from "./map-style-watch.ts"
import { HOME_BOUNDS, isDarkMode, MAP_ATTRIBUTION, readMapTokens, styleFor } from "./map-styles.ts"
import { areaTooltip } from "./map-tooltip.ts"
import {
	type AreaMapController,
	type AreaMapOptions,
	type Bounds,
	DEFAULT_LAYERS,
	type MapData,
	type MapLayerState,
} from "./map-types.ts"
import {
	applyHover,
	applyLayerFilters,
	applyMarks,
	applyMode,
	applySelection,
} from "./map-updates.ts"
import { configureMapWorker } from "./map-worker.ts"

const SELECT_PADDING = 60
const HOME_PADDING = 40

export function createMapController(
	container: HTMLElement,
	options: AreaMapOptions,
): AreaMapController {
	configureMapWorker()
	let data: MapData = {
		areas: options.areas,
		metrics: options.metrics,
		fnb: options.fnb,
		pullers: options.pullers,
	}
	let spots = indexAreas(data.areas)
	let mode = options.mode
	const layers: MapLayerState = { ...DEFAULT_LAYERS, ...options.layers }
	let selected: number | null = null
	let hovered: number | null = null
	let letters: number[] = []
	let markers: Marker[] = []

	const map = new MapLibreMap({
		container,
		style: styleFor(isDarkMode(), false),
		...cameraFor(options, spots),
		maxZoom: 18,
		locale: MAP_LOCALE,
		attributionControl: { compact: true, customAttribution: MAP_ATTRIBUTION },
	})
	map.addControl(new NavigationControl({ showCompass: false }), options.controls ?? "bottom-right")
	if (options.embeddedOn) keepPageScroll(map)
	const popup = new Popup({
		closeButton: false,
		closeOnClick: false,
		offset: 12,
		className: "pk-pop",
	})

	const layerContext = (): LayerContext => ({
		data: { ...data, spots },
		tokens: readMapTokens(),
		mode,
		layers,
		selected,
		letters,
	})
	const redrawMarkers = () => {
		const specs = markerSpecs(mode, data.metrics, letters, options.ranks)
		markers = drawMarkers(map, markers, specs, spots, options.onSelect)
	}
	const setHovered = (id: number | null) => {
		hovered = id
		applyHover(map, id)
		options.onHover?.(id)
	}
	const fitTo = (bounds: Bounds | undefined, fit: FitBoundsOptions) => {
		if (bounds) map.fitBounds(toCorners(bounds), fit)
	}

	const stopWatching = watchStyle(map, {
		addLayers: () => addAreaLayers(map, layerContext()),
		onFallback: () => options.onFallback?.(),
	})
	bindAreaEvents(map, popup, {
		hovered: () => hovered,
		hover: setHovered,
		select: (id) => options.onSelect?.(id),
		areaTip: (id) => areaTooltip(spots.get(id)?.name ?? "", mode, data.metrics[mode][id]),
	})
	redrawMarkers()

	return {
		map,
		mode: (next) => {
			if (next === mode) return
			mode = next
			applyMode(map, mode, readMapTokens())
			redrawMarkers()
		},
		layers: (next) => {
			Object.assign(layers, next)
			applyLayerFilters(map, layers)
		},
		select: (id, view = {}) => {
			selected = id
			applySelection(map, id)
			if (id === null || !view.fly) return
			const padding = view.padding ?? SELECT_PADDING
			fitTo(spots.get(id)?.bounds, { padding, maxZoom: 14, duration: 800 })
		},
		selected: () => selected,
		hover: (id) => applyHover(map, id),
		letters: (ids, padding) => {
			letters = ids.slice(0, MAX_LETTERS)
			applyMarks(map, letters)
			redrawMarkers()
			if (padding === undefined) return
			const found = letters.flatMap((id) => {
				const bounds = spots.get(id)?.bounds
				return bounds ? [bounds] : []
			})
			fitTo(unionBounds(found) ?? undefined, { padding, maxZoom: 13.5, duration: 900 })
		},
		home: (padding) => {
			map.fitBounds(HOME_BOUNDS, { padding: padding ?? HOME_PADDING, duration: 800 })
		},
		resize: () => {
			map.resize()
		},
		setData: (next) => {
			const unchanged =
				next.areas === data.areas &&
				next.metrics === data.metrics &&
				next.fnb === data.fnb &&
				next.pullers === data.pullers
			if (unchanged) return
			data = next
			spots = indexAreas(data.areas)
			refreshDataSources(map, { ...data, spots })
			redrawMarkers()
		},
		destroy: () => {
			stopWatching()
			for (const marker of markers) marker.remove()
			popup.remove()
			map.remove()
		},
	}
}

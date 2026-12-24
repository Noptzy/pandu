import type { Map as MapLibreMap, MapOptions } from "maplibre-gl"
import { toCorners, unionBounds } from "./map-geometry.ts"
import { HOME_BOUNDS, MAP_CENTER } from "./map-styles.ts"
import type { AreaMapOptions, AreaSpot } from "./map-types.ts"

type CameraOptions = Pick<MapOptions, "center" | "zoom" | "minZoom" | "bounds" | "fitBoundsOptions">

const ATTRIBUTION = ".maplibregl-ctrl-attrib"
const OPEN_CLASS = "maplibregl-compact-show"

export function cameraFor(
	options: Pick<AreaMapOptions, "zoom" | "embeddedOn">,
	spots: ReadonlyMap<number, AreaSpot>,
): CameraOptions {
	const { embeddedOn } = options
	if (!embeddedOn) return { center: MAP_CENTER, zoom: options.zoom ?? 11.6, minZoom: 10.4 }
	const found = embeddedOn.flatMap((id) => {
		const spot = spots.get(id)
		return spot ? [spot.bounds] : []
	})
	const bounds = unionBounds(found)
	return {
		minZoom: 9,
		bounds: bounds ? toCorners(bounds) : HOME_BOUNDS,
		fitBoundsOptions: { padding: 24, maxZoom: 13.5 },
	}
}

export function keepPageScroll(map: MapLibreMap): void {
	map.scrollZoom.disable()
	if (window.matchMedia?.("(pointer: coarse)").matches) map.dragPan.disable()
	map.once("load", () => {
		const note = map.getContainer().querySelector(ATTRIBUTION)
		note?.classList.remove(OPEN_CLASS)
		note?.removeAttribute("open")
	})
}

import type { MapLayerMouseEvent, Map as MapLibreMap, Popup } from "maplibre-gl"
import { LAYER_ID } from "./map-layers.ts"
import { pointTooltip } from "./map-tooltip.ts"

export type AreaEventBindings = {
	hovered: () => number | null
	hover: (id: number | null) => void
	select: (id: number) => void
	areaTip: (id: number) => string
}

function featureAreaId(event: MapLayerMouseEvent): number | null {
	const id = event.features?.[0]?.properties?.id
	return typeof id === "number" ? id : null
}

export function bindAreaEvents(map: MapLibreMap, popup: Popup, bindings: AreaEventBindings): void {
	map.on("mousemove", LAYER_ID.fill, (event) => {
		const id = featureAreaId(event)
		if (id === null) return
		if (id !== bindings.hovered()) bindings.hover(id)
		map.getCanvas().style.cursor = "pointer"
		const overPoint = map.queryRenderedFeatures(event.point, { layers: [LAYER_ID.fnb] }).length > 0
		if (!overPoint) popup.setLngLat(event.lngLat).setHTML(bindings.areaTip(id)).addTo(map)
	})
	map.on("mouseleave", LAYER_ID.fill, () => {
		bindings.hover(null)
		map.getCanvas().style.cursor = ""
		popup.remove()
	})
	map.on("click", LAYER_ID.fill, (event) => {
		const id = featureAreaId(event)
		if (id !== null) bindings.select(id)
	})
	map.on("mousemove", LAYER_ID.fnb, (event) => {
		const properties = event.features?.[0]?.properties
		if (!properties) return
		popup
			.setLngLat(event.lngLat)
			.setHTML(pointTooltip(properties.name, properties.category))
			.addTo(map)
	})
}

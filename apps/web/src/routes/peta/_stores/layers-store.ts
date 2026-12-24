import { createStore } from "@tanstack/react-store"
import { DEFAULT_LAYERS, type LayerKey, type MapLayerState } from "@web/components/features/map"

export const layersStore = createStore<MapLayerState>({ ...DEFAULT_LAYERS })

export const layerActions = {
	set(key: LayerKey, visible: boolean): void {
		layersStore.setState((state) => ({ ...state, [key]: visible }))
	},
	reset(): void {
		layersStore.setState(() => ({ ...DEFAULT_LAYERS }))
	},
}

export const selectLayers = (state: MapLayerState) => state

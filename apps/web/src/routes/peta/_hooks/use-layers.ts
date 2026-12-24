import { useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	countLayerPoints,
	LAYERS_COPY,
	type LayerKey,
	toLayerGroups,
} from "@web/components/features/map"
import { mapPointsQueryOptions } from "@web/libs/api"
import { layerActions, layersStore, selectLayers } from "../_stores/layers-store.ts"

export function useLayers() {
	const layers = useSelector(layersStore, selectLayers)
	const counts = useSuspenseQuery({ ...mapPointsQueryOptions(), select: countLayerPoints }).data

	return {
		trigger: LAYERS_COPY.trigger,
		panelLabel: LAYERS_COPY.panelLabel,
		groups: toLayerGroups(layers, counts),
		toggle: (key: LayerKey, visible: boolean) => layerActions.set(key, visible),
	}
}

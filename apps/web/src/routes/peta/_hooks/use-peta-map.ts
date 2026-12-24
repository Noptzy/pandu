import { useSuspenseQueries, useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import type { AreaMapController, AreaMapProps } from "@web/components/features/map"
import { combineMetrics, toAreaCollection, toPointCollections } from "@web/components/features/map"
import {
	AREA_PROFILE,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "@web/libs/api"
import { useEffect } from "react"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { homePadding, selectPadding } from "../_data/map-padding.ts"
import { layersStore, selectLayers } from "../_stores/layers-store.ts"
import {
	controllerActions,
	controllerStore,
	selectController,
} from "../_stores/map-controller-store.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"
import { useMapLetters } from "./use-map-letters.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

function mapNote(failed: boolean, fallback: boolean): string | null {
	if (failed) return PETA_COPY.mapFailedNote
	return fallback ? PETA_COPY.fallbackNote : null
}

function focusSelection(controller: AreaMapController, areaId: number | null): void {
	const first = controller.selected() === null
	const quiet = areaId !== null && areaId === mapStore.get().quietAreaId
	if (first && (areaId === null || quiet)) {
		controller.home(homePadding(window.innerWidth, window.innerHeight))
	}
	const fly = !quiet && areaId !== null && controller.selected() !== areaId
	controller.select(areaId, { fly, padding: selectPadding(window.innerWidth, window.innerHeight) })
	if (areaId !== null) mapActions.setQuietArea(null)
}

export function usePetaMap() {
	const selection = useMapSelection()
	const areas = useSuspenseQuery({ ...mapAreasQueryOptions(), select: toAreaCollection }).data
	const points = useSuspenseQuery({ ...mapPointsQueryOptions(), select: toPointCollections }).data
	const metrics = useSuspenseQueries({
		queries: [areaListQueryOptions(AREA_PROFILE.coffee), areaListQueryOptions(AREA_PROFILE.eatery)],
		combine: combineMetrics,
	})
	const { mode, areaId: selectedAreaId } = usePetaView()
	const hoverAreaId = useSelector(mapStore, mapSelectors.hoverAreaId)
	const fallback = useSelector(mapStore, mapSelectors.mapFallback)
	const failed = useSelector(mapStore, mapSelectors.mapFailed)
	const controller = useSelector(controllerStore, selectController)
	const layers = useSelector(layersStore, selectLayers)

	useMapLetters()

	useEffect(() => () => controllerActions.clear(), [])

	useEffect(() => {
		if (controller) focusSelection(controller, selectedAreaId)
	}, [controller, selectedAreaId])

	useEffect(() => {
		controller?.hover(hoverAreaId)
	}, [controller, hoverAreaId])

	const map: AreaMapProps = {
		areas,
		metrics,
		fnb: points.fnb,
		pullers: points.pullers,
		mode,
		layers,
		controls: "bottom-left",
		onSelect: selection.selectFromMap,
		onHover: mapActions.setHover,
		onFallback: () => mapActions.setMapFallback(true),
		onFailed: () => mapActions.setMapFailed(true),
		onReady: controllerActions.set,
	}

	return { map, note: mapNote(failed, fallback) }
}

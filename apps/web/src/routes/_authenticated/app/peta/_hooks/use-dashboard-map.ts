import { useSuspenseQueries, useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	type AreaMapController,
	type AreaMapProps,
	combineMetrics,
	toAreaCollection,
	toPointCollections,
} from "@web/components/features/map"
import {
	AREA_PROFILE,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "@web/libs/api"
import { PETA_COPY } from "@web/routes/peta/_constants/peta-copy.ts"
import {
	controllerActions,
	controllerStore,
	selectController,
} from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapSelectors, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { useEffect } from "react"
import { PAGE_COPY } from "../_constants/dashboard-copy.ts"
import { homePadding, selectPadding } from "../_data/dashboard-padding.ts"
import { dashboardActions, dashboardStore } from "../_stores/dashboard-store.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

function focusArea(controller: AreaMapController, areaId: number | null, isChosen: boolean): void {
	const opening = controller.selected() === null && !isChosen
	if (opening) controller.home(homePadding(window.innerWidth))
	const fly = !opening && areaId !== null && controller.selected() !== areaId
	controller.select(areaId, { fly, padding: selectPadding(window.innerWidth) })
}

function leave(): void {
	controllerActions.clear()
	mapActions.setMapFallback(false)
	mapActions.setMapFailed(false)
	dashboardActions.leave()
}

function mapNote(failed: boolean, fallback: boolean): string | null {
	if (failed) return PAGE_COPY.mapFailed
	return fallback ? PETA_COPY.fallbackNote : null
}

export function useDashboardMap() {
	const view = useDashboardView()
	const areas = useSuspenseQuery({ ...mapAreasQueryOptions(), select: toAreaCollection }).data
	const points = useSuspenseQuery({ ...mapPointsQueryOptions(), select: toPointCollections }).data
	const metrics = useSuspenseQueries({
		queries: [areaListQueryOptions(AREA_PROFILE.coffee), areaListQueryOptions(AREA_PROFILE.eatery)],
		combine: combineMetrics,
	})
	const layers = useSelector(dashboardStore, (state) => state.layers)
	const controller = useSelector(controllerStore, selectController)
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const fallback = useSelector(mapStore, mapSelectors.mapFallback)
	const failed = useSelector(mapStore, mapSelectors.mapFailed)
	const { areaId, isChosen } = view

	useEffect(() => leave, [])

	useEffect(() => {
		if (controller) focusArea(controller, areaId, isChosen)
	}, [controller, areaId, isChosen])

	useEffect(() => {
		controller?.letters(compareIds)
	}, [controller, compareIds])

	const map: AreaMapProps = {
		areas,
		metrics,
		fnb: points.fnb,
		pullers: points.pullers,
		mode: view.mode,
		layers,
		controls: "bottom-left",
		zoom: 11.4,
		onSelect: (id) => {
			controllerStore.get().controller?.select(id)
			view.showArea(id)
		},
		onFallback: () => mapActions.setMapFallback(true),
		onFailed: () => mapActions.setMapFailed(true),
		onReady: controllerActions.set,
	}

	return { map, note: mapNote(failed, fallback) }
}

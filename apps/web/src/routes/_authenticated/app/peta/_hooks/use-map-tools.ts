import { useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { FOCUS_TARGET, focusSoon } from "@web/components/features/area"
import { countLayerPoints, type LayerKey, toLayerGroups } from "@web/components/features/map"
import { mapPointsQueryOptions } from "@web/libs/api"
import { LEGEND_COPY, LEGEND_RAMPS } from "@web/routes/peta/_constants/legend-copy.ts"
import { findMode } from "@web/routes/peta/_constants/modes.ts"
import { buildRankingRows, filterRankingRows } from "@web/routes/peta/_data/ranking-rows.ts"
import { controllerStore } from "@web/routes/peta/_stores/map-controller-store.ts"
import { PROFILE_ITEMS, TOOLS_COPY } from "../_constants/dashboard-copy.ts"
import { selectPadding } from "../_data/dashboard-padding.ts"
import { dashboardActions, dashboardStore } from "../_stores/dashboard-store.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

const MAX_RESULTS = 6

export function useMapTools() {
	const view = useDashboardView()
	const counts = useSuspenseQuery({ ...mapPointsQueryOptions(), select: countLayerPoints }).data
	const layers = useSelector(dashboardStore, (state) => state.layers)
	const layersOpen = useSelector(dashboardStore, (state) => state.layersOpen)
	const searchText = useSelector(dashboardStore, (state) => state.searchText)
	const query = searchText.trim()
	const matches = query
		? filterRankingRows(buildRankingRows(view.summaries, view.mode), query).slice(0, MAX_RESULTS)
		: []

	const pick = (areaId: number) => {
		controllerStore.get().controller?.select(areaId, {
			fly: true,
			padding: selectPadding(window.innerWidth),
		})
		dashboardActions.setSearchText("")
		view.showArea(areaId)
		focusSoon(FOCUS_TARGET.card)
	}

	return {
		searchText,
		setSearchText: dashboardActions.setSearchText,
		onSearchKey: (event: { key: string }) => {
			const [first] = matches
			if (event.key === "Enter" && first) pick(first.id)
			if (event.key === "Escape") dashboardActions.setSearchText("")
		},
		results: matches.map((row) => ({
			id: row.id,
			name: row.name,
			score: `${TOOLS_COPY.score} ${row.value}`,
		})),
		emptyText: query && matches.length === 0 ? `${TOOLS_COPY.noMatch} "${query}"` : null,
		pick,
		mode: view.mode,
		profiles: PROFILE_ITEMS,
		setMode: (id: string) => {
			const mode = findMode(id)
			if (mode && mode !== "sebaran") view.setMode(mode)
		},
		ramps: LEGEND_RAMPS,
		low: LEGEND_COPY[view.mode].low,
		high: LEGEND_COPY[view.mode].high,
		layersOpen,
		toggleLayers: dashboardActions.toggleLayers,
		layers: toLayerGroups(layers, counts).flatMap((group) => group.rows),
		setLayer: (key: LayerKey, visible: boolean) => dashboardActions.setLayer(key, visible),
	}
}

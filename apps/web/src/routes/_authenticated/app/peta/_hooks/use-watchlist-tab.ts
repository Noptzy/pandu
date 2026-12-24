import { useQuery } from "@tanstack/react-query"
import {
	AREA_CARD_COPY,
	CARD_STATE,
	FOCUS_TARGET,
	focusSoon,
	toCardProblem,
	toCardState,
} from "@web/components/features/area"
import { watchlistQueryOptions } from "@web/libs/api"
import { controllerStore } from "@web/routes/peta/_stores/map-controller-store.ts"
import { WATCHLIST_COPY } from "../_constants/dashboard-copy.ts"
import { selectPadding } from "../_data/dashboard-padding.ts"
import { toWatchlistRows, type WatchlistRow } from "../_data/watchlist-view.ts"
import { dashboardActions } from "../_stores/dashboard-store.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

export function useWatchlistTab() {
	const view = useDashboardView()
	const query = useQuery(watchlistQueryOptions())
	const state = toCardState(query)
	const rows = toWatchlistRows(query.data ?? [])

	return {
		loadingLabel: WATCHLIST_COPY.loading,
		isLoading: state === CARD_STATE.loading,
		problem:
			state === CARD_STATE.error
				? toCardProblem({
						error: query.error,
						missing: WATCHLIST_COPY.missing,
						title: WATCHLIST_COPY.problemTitle,
						retryLabel: AREA_CARD_COPY.retry,
						retry: () => void query.refetch(),
					})
				: null,
		isEmpty: query.data !== undefined && rows.length === 0,
		rows,
		open: (row: WatchlistRow) => {
			controllerStore.get().controller?.select(row.areaId, {
				fly: true,
				padding: selectPadding(window.innerWidth),
			})
			view.showArea(row.areaId, row.profile)
			focusSoon(FOCUS_TARGET.card)
		},
		askRemove: (row: WatchlistRow) =>
			dashboardActions.askRemoval({ id: row.id, areaName: row.areaName }),
	}
}

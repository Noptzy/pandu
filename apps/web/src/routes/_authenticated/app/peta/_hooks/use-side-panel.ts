import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { MIN_COMPARE } from "@web/components/features/area"
import { watchlistQueryOptions } from "@web/libs/api"
import { mapSelectors, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { PANEL_COPY } from "../_constants/dashboard-copy.ts"
import { DASHBOARD_TABS } from "../_schema/dashboard-search.ts"
import { dashboardActions, dashboardStore } from "../_stores/dashboard-store.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

export function useSidePanel() {
	const view = useDashboardView()
	const saved = useQuery(watchlistQueryOptions()).data?.length ?? 0
	const compared = useSelector(mapStore, mapSelectors.compareIds).length
	const closed = useSelector(dashboardStore, (state) => state.panelClosed)
	const counts = { rincian: 0, incaran: saved, banding: compared }

	return {
		tab: view.tab,
		tabs: DASHBOARD_TABS.map((id) => ({ id, label: PANEL_COPY[id], count: counts[id] || null })),
		changeTab: (next: string) => {
			const tab = DASHBOARD_TABS.find((id) => id === next)
			if (tab) view.setTab(tab)
		},
		isWide: view.tab === "banding" && compared >= MIN_COMPARE,
		closed,
		close: dashboardActions.closePanel,
		reopen: dashboardActions.openPanel,
	}
}

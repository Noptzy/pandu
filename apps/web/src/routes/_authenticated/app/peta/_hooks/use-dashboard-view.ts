import { useQuery, useSuspenseQuery } from "@tanstack/react-query"
import { getRouteApi } from "@tanstack/react-router"
import type { MethodProfile } from "@web/components/features/area"
import { areaListQueryOptions } from "@web/libs/api"
import { businessQueryOptions } from "@web/libs/auth"
import { PROFILE_AREA } from "@web/routes/peta/_constants/modes.ts"
import { defaultAreaId, homeProfile } from "../_data/default-selection.ts"
import type { DashboardSearch, DashboardTab } from "../_schema/dashboard-search.ts"
import { dashboardActions } from "../_stores/dashboard-store.ts"

const dashboardRoute = getRouteApi("/_authenticated/app/peta/")

export function useDashboardView() {
	const search = dashboardRoute.useSearch()
	const navigate = dashboardRoute.useNavigate()
	const business = useQuery(businessQueryOptions())
	const home = homeProfile(business.data)
	const mode = search.mode ?? home
	const summaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[mode])).data
	const homeSummaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[home])).data
	const isChosen = search.area !== undefined
	const fallbackId = business.isPending ? null : defaultAreaId(business.data, homeSummaries)

	const goTo = (next: Partial<DashboardSearch>) => {
		void navigate({ search: (previous) => ({ ...previous, ...next }) })
	}

	return {
		mode,
		tab: search.tab ?? "rincian",
		areaId: search.area ?? fallbackId,
		isChosen,
		isDeciding: !isChosen && business.isPending,
		summaries,
		clearArea: () => goTo({ area: undefined }),
		setMode: (next: MethodProfile) => goTo({ mode: next }),
		setTab: (tab: DashboardTab) => goTo({ tab: tab === "rincian" ? undefined : tab }),
		showArea: (areaId: number, next: MethodProfile = mode) => {
			dashboardActions.openPanel()
			goTo({ area: areaId, mode: next === home ? undefined : next, tab: undefined })
		},
	}
}

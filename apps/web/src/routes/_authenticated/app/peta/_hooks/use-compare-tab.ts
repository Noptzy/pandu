import { keepPreviousData, useQuery } from "@tanstack/react-query"
import { useNavigate } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import {
	AREA_CARD_COPY,
	CARD_STATE,
	COMPARE_COPY,
	FOCUS_TARGET,
	focusNow,
	focusSoon,
	MIN_COMPARE,
	neighborOf,
	removeFocusTarget,
	toCardProblem,
	toCardState,
	toCompareView,
} from "@web/components/features/area"
import { areaCompareQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "@web/routes/peta/_constants/modes.ts"
import { mapActions, mapSelectors, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { COMPARE_TAB_COPY } from "../_constants/dashboard-copy.ts"
import { compareQuestion } from "../_data/compare-question.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

export function useCompareTab() {
	const view = useDashboardView()
	const navigate = useNavigate()
	const ids = useSelector(mapStore, mapSelectors.compareIds)
	const enough = ids.length >= MIN_COMPARE
	const query = useQuery({
		...areaCompareQueryOptions(ids, PROFILE_AREA[view.mode]),
		enabled: enough,
		placeholderData: keepPreviousData,
	})
	const state = toCardState(query)
	const names = ids.flatMap((id) => view.summaries.find((item) => item.id === id)?.name ?? [])
	const table =
		enough && query.data
			? toCompareView(query.data, ids, view.mode, !query.isPlaceholderData)
			: null
	const [firstName] = names

	return {
		empty: enough
			? null
			: {
					title: COMPARE_TAB_COPY.emptyTitle,
					text: firstName
						? `${firstName} ${COMPARE_TAB_COPY.picked} ${COMPARE_TAB_COPY.emptyText}`
						: COMPARE_TAB_COPY.emptyText,
				},
		isLoading: enough && state === CARD_STATE.loading,
		loadingLabel: COMPARE_COPY.loading,
		problem:
			enough && state === CARD_STATE.error
				? toCardProblem({
						error: query.error,
						missing: COMPARE_COPY.missing,
						title: COMPARE_COPY.problemTitle,
						retryLabel: AREA_CARD_COPY.retry,
						retry: () => void query.refetch(),
						resetLabel: COMPARE_COPY.reset,
						reset: mapActions.clearCompare,
					})
				: null,
		table,
		tableLabel: COMPARE_COPY.tableLabel,
		factorColumn: COMPARE_COPY.factorColumn,
		winnerLabel: COMPARE_COPY.winner,
		askLabel: COMPARE_TAB_COPY.ask,
		remove: (areaId: number) => {
			const next = neighborOf(ids, areaId)
			const stays = ids.length > MIN_COMPARE
			if (stays && next !== null) focusNow(removeFocusTarget(next))
			mapActions.toggleCompare(areaId)
			if (!stays) focusSoon(FOCUS_TARGET.card)
		},
		ask: () => {
			void navigate({
				to: "/app/chat",
				search: { tanya: compareQuestion(names, view.mode) },
			})
		},
	}
}

import { useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	COMPARE_COPY,
	FOCUS_TARGET,
	focusSoon,
	MIN_COMPARE,
	toCompareChips,
} from "@web/components/features/area"
import { areaListQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useCompareBar() {
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const panelView = useSelector(mapStore, mapSelectors.panelView)
	const { profile } = usePetaView()
	const summaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[profile])).data
	const canOpen = compareIds.length >= MIN_COMPARE
	const viewing = canOpen && panelView === "compare"

	return {
		visible: compareIds.length > 0 && !viewing,
		label: COMPARE_COPY.barLabel,
		focusTarget: FOCUS_TARGET.compareBar,
		chips: toCompareChips(compareIds, summaries),
		canOpen,
		hint: canOpen ? null : COMPARE_COPY.pickMore,
		openLabel: COMPARE_COPY.open,
		clearLabel: COMPARE_COPY.clear,
		open: () => {
			mapActions.showCompare()
			focusSoon(FOCUS_TARGET.card)
		},
		clear: mapActions.clearCompare,
	}
}

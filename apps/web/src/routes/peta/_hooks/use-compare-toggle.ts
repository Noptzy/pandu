import { useSelector } from "@tanstack/react-store"
import { COMPARE_COPY } from "@web/components/features/area"
import { pushToast } from "@web/components/ui"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"

export function useCompareToggle(areaId: number) {
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)

	return {
		isCompared: compareIds.includes(areaId),
		toggle: () => {
			if (mapActions.toggleCompare(areaId) === "full") {
				pushToast({ kind: "info", title: COMPARE_COPY.fullTitle, text: COMPARE_COPY.fullHint })
			}
		},
	}
}

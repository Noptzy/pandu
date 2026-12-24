import { useSuspenseQuery } from "@tanstack/react-query"
import { AREA_CARD_COPY } from "@web/components/features/area"
import type { IconName } from "@web/components/ui"
import { areaListQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { toAreaCardView } from "../_data/area-card-view.ts"
import { toSelectionSummary } from "../_data/side-panel-view.ts"
import { ACCOUNT_PROMPT, accountPromptActions } from "../_stores/account-prompt-store.ts"
import { useAreaDetail } from "./use-area-detail.ts"
import { useCompareToggle } from "./use-compare-toggle.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useAreaCard(areaId: number) {
	const { mode } = usePetaView()
	const area = useAreaDetail(areaId)
	const selection = useMapSelection()
	const compare = useCompareToggle(areaId)
	const summaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[area.profile])).data
	const summary = summaries.find((item) => item.id === areaId)
	const body = area.detail ? toAreaCardView(area.detail) : null
	const compareIcon: IconName = compare.isCompared ? "check" : "cols"
	const base = summary ? toSelectionSummary(summary, summaries.length, mode, area.profile) : null

	return {
		header: base,
		closeLabel: PETA_COPY.closeDetail,
		close: selection.clear,
		isLoading: area.isLoading,
		body,
		problem: area.problem,
		loadingLabel: AREA_CARD_COPY.loading,
		compare: {
			label: compare.isCompared ? AREA_CARD_COPY.compareRemove : AREA_CARD_COPY.compareAdd,
			icon: compareIcon,
			pressed: compare.isCompared,
			toggle: compare.toggle,
		},
		save: {
			label: AREA_CARD_COPY.save,
			open: () => accountPromptActions.open(ACCOUNT_PROMPT.save),
		},
	}
}

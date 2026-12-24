import { useSuspenseQuery } from "@tanstack/react-query"
import { AREA_CARD_COPY, DENSITY_CARD_COPY, PROFILE_LABELS } from "@web/components/features/area"
import { AREA_PROFILE, areaListQueryOptions } from "@web/libs/api"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { toDensityCardView, toDensityScoreChoices } from "../_data/density-card-view.ts"
import { toSelectionSummary } from "../_data/side-panel-view.ts"
import { useAreaDetail } from "./use-area-detail.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useAreaDensityCard(areaId: number) {
	const area = useAreaDetail(areaId)
	const selection = useMapSelection()
	const { mode } = usePetaView()
	const coffee = useSuspenseQuery(areaListQueryOptions(AREA_PROFILE.coffee)).data
	const eatery = useSuspenseQuery(areaListQueryOptions(AREA_PROFILE.eatery)).data
	const summaries = area.profile === "kopi" ? coffee : eatery
	const summary = summaries.find((item) => item.id === areaId)
	const body = area.detail ? toDensityCardView(area.detail, area.profile) : null
	const base = summary ? toSelectionSummary(summary, summaries.length, mode, area.profile) : null

	return {
		header: base,
		closeLabel: PETA_COPY.closeDetail,
		close: selection.clear,
		isLoading: area.isLoading,
		body,
		problem: area.problem,
		loadingLabel: AREA_CARD_COPY.loading,
		scores: toDensityScoreChoices(areaId, coffee, eatery),
		showScore: selection.setMode,
		primaryLabel: `${DENSITY_CARD_COPY.viewScore} ${PROFILE_LABELS[area.profile]}`,
		showProfile: () => selection.setMode(area.profile),
	}
}

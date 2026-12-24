import { useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { MIN_COMPARE } from "@web/components/features/area"
import { areaListQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { PANEL_KIND, type PanelKind } from "../_constants/panel-kind.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { type PanelPromptView, panelKind, selectionOf } from "../_data/side-panel-view.ts"
import { mapSelectors, mapStore } from "../_stores/map-store.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useSidePanel() {
	const { mode, profile, areaId } = usePetaView()
	const selection = useMapSelection()
	const panelView = useSelector(mapStore, mapSelectors.panelView)
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const summaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[profile])).data
	const kind = panelKind(panelView, compareIds.length, selectionOf(areaId, summaries))
	const cardId = kind === PANEL_KIND.detail ? areaId : null
	const isDensity = mode === "sebaran"

	return {
		kind,
		label: PETA_COPY.panelLabel,
		prompt: promptOf(kind, selection.clear),
		areaCard: cardId !== null && !isDensity ? { id: cardId } : null,
		densityCard: cardId !== null && isDensity ? { id: cardId } : null,
		showCompare: kind === PANEL_KIND.compare && compareIds.length >= MIN_COMPARE,
	}
}

function promptOf(kind: PanelKind, clear: () => void): PanelPromptView | null {
	if (kind === PANEL_KIND.empty) {
		return {
			title: PETA_COPY.promptTitle,
			hint: PETA_COPY.promptHint,
			actionLabel: "",
			onAction: null,
		}
	}
	if (kind === PANEL_KIND.missing) {
		return {
			title: PETA_COPY.missingAreaTitle,
			hint: PETA_COPY.missingAreaHint,
			actionLabel: PETA_COPY.missingAreaClose,
			onAction: clear,
		}
	}
	return null
}

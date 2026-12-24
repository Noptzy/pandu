import { useSelector } from "@tanstack/react-store"
import { LEFT_PANEL_TITLE } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"

export function useLeftPanel() {
	const expanded = useSelector(mapStore, mapSelectors.listExpanded)
	const tab = useSelector(mapStore, mapSelectors.tab)

	return {
		tab,
		tabsLabel: PETA_COPY.tabsLabel,
		title: LEFT_PANEL_TITLE,
		assistantLabel: PETA_COPY.assistantTab,
		setTab: (id: string) => {
			mapActions.setTab(id === "asisten" ? "asisten" : "jelajah")
			if (id === "asisten") mapActions.expandList()
		},
		expanded,
		toggleLabel: expanded ? PETA_COPY.collapseList : PETA_COPY.expandList,
		toggle: mapActions.toggleList,
	}
}

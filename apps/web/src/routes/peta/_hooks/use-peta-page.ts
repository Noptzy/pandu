import { useSelector } from "@tanstack/react-store"
import { useEffect } from "react"
import { isEditableTarget } from "../_data/editable-target.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export function usePetaPage() {
	const view = usePetaView()
	const selection = useMapSelection()
	const panelView = useSelector(mapStore, mapSelectors.panelView)
	const hasPanel = view.areaId !== null || panelView === "compare"
	const closePanel = selection.closePanel

	useEffect(() => {
		if (!hasPanel) return
		const onKeyDown = (event: KeyboardEvent) => {
			if (event.key !== "Escape" || event.defaultPrevented || isEditableTarget(event.target)) return
			closePanel()
		}
		document.addEventListener("keydown", onKeyDown)
		return () => document.removeEventListener("keydown", onKeyDown)
	}, [hasPanel, closePanel])

	return {
		methodOpen: useSelector(mapStore, mapSelectors.methodOpen),
		methodProfile: view.profile,
		setMethodOpen: mapActions.setMethodOpen,
	}
}

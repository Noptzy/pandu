import { useSelector } from "@tanstack/react-store"
import { MIN_COMPARE } from "@web/components/features/area"
import { useEffect } from "react"
import { comparePadding } from "../_data/map-padding.ts"
import { controllerStore, selectController } from "../_stores/map-controller-store.ts"
import { mapSelectors, mapStore } from "../_stores/map-store.ts"

export function useMapLetters(): void {
	const controller = useSelector(controllerStore, selectController)
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const panelView = useSelector(mapStore, mapSelectors.panelView)
	const viewing = panelView === "compare" && compareIds.length >= MIN_COMPARE

	useEffect(() => {
		const padding = viewing ? comparePadding(window.innerWidth, window.innerHeight) : undefined
		controller?.letters(compareIds, padding)
	}, [controller, compareIds, viewing])
}

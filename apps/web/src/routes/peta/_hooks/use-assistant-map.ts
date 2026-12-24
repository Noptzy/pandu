import { getRouteApi } from "@tanstack/react-router"
import { MIN_COMPARE } from "@web/components/features/area"
import { type AssistantMapEffect, onAssistantMap } from "@web/components/features/assistant"
import { useEffect, useRef } from "react"
import { DEFAULT_MODE } from "../_constants/modes.ts"
import { isWide, selectPadding } from "../_data/map-padding.ts"
import type { PetaSearch } from "../_schema/peta-search.ts"
import { controllerStore } from "../_stores/map-controller-store.ts"
import { mapActions } from "../_stores/map-store.ts"
import { usePetaView } from "./use-peta-view.ts"

const petaRoute = getRouteApi("/peta/")

function highlight(areaId: number): void {
	controllerStore.get().controller?.select(areaId, {
		fly: true,
		padding: selectPadding(window.innerWidth, window.innerHeight),
	})
}

export function useAssistantMap(): void {
	const navigate = petaRoute.useNavigate()
	const { mode } = usePetaView()

	const apply = (effect: AssistantMapEffect) => {
		const wide = isWide(window.innerWidth)
		const next: Partial<PetaSearch> = {}
		if (effect.mode) {
			if (effect.mode === "sebaran" && mode !== "sebaran") mapActions.rememberProfile(mode)
			next.mode = effect.mode === DEFAULT_MODE ? undefined : effect.mode
		}
		if (effect.select !== null) {
			if (wide) {
				mapActions.showDetail()
				next.area = effect.select
			} else highlight(effect.select)
		}
		if (effect.compare.length >= MIN_COMPARE) {
			mapActions.setCompare(effect.compare)
			if (wide) mapActions.showCompare()
		}
		if (Object.keys(next).length > 0) {
			void navigate({ search: (previous) => ({ ...previous, ...next }) })
		}
	}
	const latest = useRef(apply)

	useEffect(() => {
		latest.current = apply
	})

	useEffect(() => onAssistantMap((effect) => latest.current(effect)), [])
}

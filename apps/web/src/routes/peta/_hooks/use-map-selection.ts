import { getRouteApi } from "@tanstack/react-router"
import { FOCUS_TARGET, focusSoon } from "@web/components/features/area"
import { DEFAULT_MODE, findMode } from "../_constants/modes.ts"
import { selectPadding } from "../_data/map-padding.ts"
import type { PetaSearch } from "../_schema/peta-search.ts"
import { controllerStore } from "../_stores/map-controller-store.ts"
import { mapActions } from "../_stores/map-store.ts"
import { usePetaView } from "./use-peta-view.ts"

const petaRoute = getRouteApi("/peta/")

const DIGITS = /^\d+$/

function parseAreaId(key: string | number): number | null {
	const value = typeof key === "string" ? (DIGITS.test(key) ? Number(key) : Number.NaN) : key
	return Number.isInteger(value) && value >= 0 ? value : null
}

function recenter(areaId: number): void {
	controllerStore.get().controller?.select(areaId, {
		fly: true,
		padding: selectPadding(window.innerWidth, window.innerHeight),
	})
}

export function useMapSelection() {
	const navigate = petaRoute.useNavigate()
	const view = usePetaView()

	const goTo = (next: Partial<PetaSearch>) => {
		void navigate({ search: (previous) => ({ ...previous, ...next }) })
	}

	return {
		selectFromList: (key: string | number) => {
			const areaId = parseAreaId(key)
			if (areaId === null) return
			mapActions.showDetail()
			if (areaId === view.areaId) recenter(areaId)
			else goTo({ area: areaId })
			focusSoon(FOCUS_TARGET.card)
		},
		selectFromMap: (areaId: number) => {
			mapActions.showDetail()
			if (areaId !== view.areaId) {
				controllerStore.get().controller?.select(areaId)
				goTo({ area: areaId })
			}
			focusSoon(FOCUS_TARGET.card)
		},
		clear: () => goTo({ area: undefined }),
		closePanel: () => {
			mapActions.showDetail()
			if (view.areaId !== null) goTo({ area: undefined })
		},
		setMode: (id: string) => {
			const mode = findMode(id)
			if (!mode) return
			if (mode === "sebaran" && view.mode !== "sebaran") mapActions.rememberProfile(view.mode)
			goTo({ mode: mode === DEFAULT_MODE ? undefined : mode })
		},
	}
}

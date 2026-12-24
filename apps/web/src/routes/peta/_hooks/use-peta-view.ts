import { getRouteApi } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import { DEFAULT_MODE } from "../_constants/modes.ts"
import { profileOf } from "../_data/peta-view.ts"
import { mapSelectors, mapStore } from "../_stores/map-store.ts"

const petaRoute = getRouteApi("/peta/")

export function usePetaView() {
	const search = petaRoute.useSearch()
	const remembered = useSelector(mapStore, mapSelectors.rememberedProfile)
	const mode = search.mode ?? DEFAULT_MODE

	return { mode, areaId: search.area ?? null, profile: profileOf(mode, remembered) }
}

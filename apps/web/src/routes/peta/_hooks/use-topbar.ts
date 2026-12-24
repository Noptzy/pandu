import { MODE_ITEMS } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { mapActions } from "../_stores/map-store.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useTopbar() {
	const { mode } = usePetaView()
	const selection = useMapSelection()

	return {
		title: PETA_COPY.title,
		modeItems: MODE_ITEMS,
		mode,
		setMode: selection.setMode,
		openMethod: () => mapActions.setMethodOpen(true),
	}
}

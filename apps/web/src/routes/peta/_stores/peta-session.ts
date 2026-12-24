import { layerActions } from "./layers-store.ts"
import { mapActions } from "./map-store.ts"

export function enterPeta(): void {
	mapActions.reset()
	layerActions.reset()
}

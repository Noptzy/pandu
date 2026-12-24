import { options } from "@web/components/features/map/__tests__/map-fixtures.ts"
import { createMapController } from "@web/components/features/map/map-controller.ts"

export function makeController() {
	return createMapController(document.createElement("div"), options())
}

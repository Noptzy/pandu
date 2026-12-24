import { createStore } from "@tanstack/react-store"
import type { AreaMapController } from "@web/components/features/map"

export type ControllerState = { controller: AreaMapController | null }

export const controllerStore = createStore<ControllerState>({ controller: null })

export const controllerActions = {
	set(controller: AreaMapController): void {
		controllerStore.setState(() => ({ controller }))
	},
	clear(): void {
		controllerStore.setState(() => ({ controller: null }))
	},
}

export const selectController = (state: ControllerState) => state.controller

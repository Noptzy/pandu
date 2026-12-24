import { createStore } from "@tanstack/react-store"
import { DEFAULT_LAYERS, type LayerKey, type MapLayerState } from "@web/components/features/map"

export type RemovalTarget = { id: string; areaName: string }

export type DashboardState = {
	layers: MapLayerState
	layersOpen: boolean
	panelClosed: boolean
	searchText: string
	removal: RemovalTarget | null
}

export const DASHBOARD_LAYERS: MapLayerState = { ...DEFAULT_LAYERS, kudapan: false, kampus: true }

const INITIAL_STATE: DashboardState = {
	layers: DASHBOARD_LAYERS,
	layersOpen: false,
	panelClosed: false,
	searchText: "",
	removal: null,
}

export const dashboardStore = createStore<DashboardState>(INITIAL_STATE)

function patch(next: Partial<DashboardState>): void {
	dashboardStore.setState((state) => ({ ...state, ...next }))
}

export const dashboardActions = {
	reset(): void {
		patch(INITIAL_STATE)
	},
	leave(): void {
		patch({ ...INITIAL_STATE, layers: dashboardStore.get().layers })
	},
	setLayer(key: LayerKey, visible: boolean): void {
		patch({ layers: { ...dashboardStore.get().layers, [key]: visible } })
	},
	toggleLayers(): void {
		patch({ layersOpen: !dashboardStore.get().layersOpen })
	},
	openPanel(): void {
		patch({ panelClosed: false })
	},
	closePanel(): void {
		patch({ panelClosed: true })
	},
	setSearchText(searchText: string): void {
		patch({ searchText })
	},
	askRemoval(removal: RemovalTarget): void {
		patch({ removal })
	},
	dismissRemoval(): void {
		patch({ removal: null })
	},
}

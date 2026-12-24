import { createStore } from "@tanstack/react-store"
import type { MethodProfile } from "@web/components/features/area"
import { MAX_COMPARE, MIN_COMPARE } from "@web/components/features/area"

export type PanelView = "detail" | "compare"
export type CompareResult = "added" | "removed" | "full"
export type PanelTabId = "jelajah" | "asisten"

export type MapState = {
	rememberedProfile: MethodProfile
	hoverAreaId: number | null
	quietAreaId: number | null
	searchText: string
	compareIds: readonly number[]
	panelView: PanelView
	listExpanded: boolean
	tab: PanelTabId
	methodOpen: boolean
	mapFallback: boolean
	mapFailed: boolean
}

const INITIAL_STATE: MapState = {
	rememberedProfile: "kopi",
	hoverAreaId: null,
	quietAreaId: null,
	searchText: "",
	compareIds: [],
	panelView: "detail",
	listExpanded: false,
	tab: "jelajah",
	methodOpen: false,
	mapFallback: false,
	mapFailed: false,
}

export const mapStore = createStore<MapState>(INITIAL_STATE)

function patch(next: Partial<MapState>): void {
	mapStore.setState((state) => ({ ...state, ...next }))
}

function withCompare(state: MapState, compareIds: readonly number[]): MapState {
	const keepsCompare = state.panelView === "compare" && compareIds.length >= MIN_COMPARE
	return { ...state, compareIds, panelView: keepsCompare ? "compare" : "detail" }
}

export const mapActions = {
	reset(): void {
		mapStore.setState(() => INITIAL_STATE)
	},
	rememberProfile(profile: MethodProfile): void {
		if (mapStore.get().rememberedProfile !== profile) patch({ rememberedProfile: profile })
	},
	setHover(areaId: number | null): void {
		if (mapStore.get().hoverAreaId !== areaId) patch({ hoverAreaId: areaId })
	},
	releaseHover(areaId: number): void {
		if (mapStore.get().hoverAreaId === areaId) patch({ hoverAreaId: null })
	},
	setQuietArea(areaId: number | null): void {
		if (mapStore.get().quietAreaId !== areaId) patch({ quietAreaId: areaId })
	},
	setSearchText(text: string): void {
		patch({ searchText: text })
	},
	toggleCompare(areaId: number): CompareResult {
		const { compareIds } = mapStore.get()
		if (compareIds.includes(areaId)) {
			mapStore.setState((state) =>
				withCompare(
					state,
					compareIds.filter((id) => id !== areaId),
				),
			)
			return "removed"
		}
		if (compareIds.length >= MAX_COMPARE) return "full"
		mapStore.setState((state) => withCompare(state, [...compareIds, areaId]))
		return "added"
	},
	setCompare(areaIds: readonly number[]): void {
		const compareIds = [...new Set(areaIds)].slice(0, MAX_COMPARE)
		mapStore.setState((state) => withCompare(state, compareIds))
	},
	setTab(tab: PanelTabId): void {
		if (mapStore.get().tab !== tab) patch({ tab })
	},
	clearCompare(): void {
		mapStore.setState((state) => withCompare(state, []))
	},
	showCompare(): void {
		const { compareIds } = mapStore.get()
		if (compareIds.length >= MIN_COMPARE) patch({ panelView: "compare" })
	},
	showDetail(): void {
		if (mapStore.get().panelView !== "detail") patch({ panelView: "detail" })
	},
	toggleList(): void {
		mapStore.setState((state) => ({ ...state, listExpanded: !state.listExpanded }))
	},
	expandList(): void {
		patch({ listExpanded: true })
	},
	collapseList(): void {
		patch({ listExpanded: false })
	},
	setMethodOpen(open: boolean): void {
		patch({ methodOpen: open })
	},
	setMapFallback(fallback: boolean): void {
		patch({ mapFallback: fallback })
	},
	setMapFailed(failed: boolean): void {
		patch({ mapFailed: failed })
	},
}

export const mapSelectors = {
	rememberedProfile: (state: MapState) => state.rememberedProfile,
	hoverAreaId: (state: MapState) => state.hoverAreaId,
	searchText: (state: MapState) => state.searchText,
	compareIds: (state: MapState) => state.compareIds,
	panelView: (state: MapState) => state.panelView,
	listExpanded: (state: MapState) => state.listExpanded,
	tab: (state: MapState) => state.tab,
	methodOpen: (state: MapState) => state.methodOpen,
	mapFallback: (state: MapState) => state.mapFallback,
	mapFailed: (state: MapState) => state.mapFailed,
}

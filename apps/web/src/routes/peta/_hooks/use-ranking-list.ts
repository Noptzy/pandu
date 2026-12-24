import { useSuspenseQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { areaListQueryOptions } from "@web/libs/api"
import { useEffect } from "react"
import { MODE_COPY, MODE_PROFILE } from "../_constants/modes.ts"
import { PETA_COPY, SEARCH_ECHO_LIMIT } from "../_constants/peta-copy.ts"
import { buildRankingRows, filterRankingRows, type RankingRow } from "../_data/ranking-rows.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

export type RankingRowView = RankingRow & { isSelected: boolean; isHot: boolean }

export type RankingEmptyView = {
	readonly title: string
	readonly hint: string
	readonly canClear: boolean
}

function scrollRowIntoView(areaId: number): void {
	const row = document.querySelector(`[role='listbox'] [data-key='${areaId}']`)
	row?.scrollIntoView?.({ block: "nearest", behavior: "smooth" })
}

function echoOf(text: string): string {
	const trimmed = text.trim()
	return trimmed.length > SEARCH_ECHO_LIMIT ? `${trimmed.slice(0, SEARCH_ECHO_LIMIT)}…` : trimmed
}

function emptyView(total: number, searchText: string): RankingEmptyView {
	if (total === 0) {
		return { title: PETA_COPY.noDataTitle, hint: PETA_COPY.noDataHint, canClear: false }
	}
	return {
		title: `${PETA_COPY.noMatchTitle}: “${echoOf(searchText)}”`,
		hint: PETA_COPY.noMatchHint,
		canClear: true,
	}
}

export function useRankingList() {
	const { mode, areaId: selectedAreaId } = usePetaView()
	const searchText = useSelector(mapStore, mapSelectors.searchText)
	const hoverAreaId = useSelector(mapStore, mapSelectors.hoverAreaId)
	const selection = useMapSelection()
	const summaries = useSuspenseQuery(areaListQueryOptions(MODE_PROFILE[mode])).data

	const allRows = buildRankingRows(summaries, mode)
	const rows: readonly RankingRowView[] = filterRankingRows(allRows, searchText).map((row) => {
		const isSelected = row.id === selectedAreaId
		return {
			...row,
			label: isSelected ? `${row.label}, ${PETA_COPY.selectedSuffix}` : row.label,
			isSelected,
			isHot: row.id === hoverAreaId,
		}
	})

	useEffect(() => {
		if (selectedAreaId === null) return
		const frame = requestAnimationFrame(() => scrollRowIntoView(selectedAreaId))
		return () => cancelAnimationFrame(frame)
	}, [selectedAreaId])

	return {
		title: MODE_COPY[mode].listTitle,
		subtitle: MODE_COPY[mode].listSubtitle,
		searchLabel: PETA_COPY.searchLabel,
		searchPlaceholder: PETA_COPY.searchPlaceholder,
		clearLabel: PETA_COPY.clearSearch,
		searchText,
		rows,
		empty: rows.length === 0 ? emptyView(allRows.length, searchText) : null,
		setSearchText: mapActions.setSearchText,
		clearSearch: () => mapActions.setSearchText(""),
		selectedKey: selectedAreaId,
		select: selection.selectFromList,
		hover: (areaId: number, hovering: boolean) =>
			hovering ? mapActions.setHover(areaId) : mapActions.releaseHover(areaId),
		submitSearch: (event: { key: string }) => {
			const [first] = rows
			if (event.key === "Enter" && first) selection.selectFromList(first.id)
		},
	}
}

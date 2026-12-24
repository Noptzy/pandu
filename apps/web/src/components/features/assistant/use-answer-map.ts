import { useSuspenseQueries, useSuspenseQuery } from "@tanstack/react-query"
import {
	type AreaMapProps,
	combineMetrics,
	type MapLayerState,
	toAreaCollection,
	toPointCollections,
} from "@web/components/features/map"
import {
	AREA_PROFILE,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "@web/libs/api"
import type { AnswerMode } from "./answer-profile.ts"
import { byRank } from "./area-table-rows.ts"

const NO_AREAS: readonly number[] = []

const MODE_LAYERS: Record<AnswerMode, Partial<MapLayerState>> = {
	kopi: { kafe: true, resto: false, kudapan: false },
	makan: { kafe: false, resto: true, kudapan: false },
	sebaran: { kafe: true, resto: true, kudapan: true },
}

export type AnswerMapInput = {
	readonly mode: AnswerMode
	readonly areaIds: readonly number[]
	readonly pickedArea: number | null
	readonly onPick: (areaId: number) => void
}

export function useAnswerMap(input: AnswerMapInput): AreaMapProps {
	const areas = useSuspenseQuery({ ...mapAreasQueryOptions(), select: toAreaCollection }).data
	const points = useSuspenseQuery({ ...mapPointsQueryOptions(), select: toPointCollections }).data
	const metrics = useSuspenseQueries({
		queries: [areaListQueryOptions(AREA_PROFILE.coffee), areaListQueryOptions(AREA_PROFILE.eatery)],
		combine: combineMetrics,
	})
	const letterIds = byRank(
		input.areaIds.map((id) => ({ id, rank: metrics[input.mode][id]?.rank ?? id })),
	).map((area) => area.id)
	const single = input.areaIds.length === 1 ? (input.areaIds[0] ?? null) : null

	return {
		areas,
		metrics,
		fnb: points.fnb,
		pullers: points.pullers,
		mode: input.mode,
		layers: MODE_LAYERS[input.mode],
		controls: "top-right",
		ranks: input.areaIds.length === 0,
		embeddedOn: input.areaIds,
		letterIds: letterIds.length > 1 ? letterIds : NO_AREAS,
		selectedId: input.pickedArea ?? single,
		onSelect: input.onPick,
	}
}

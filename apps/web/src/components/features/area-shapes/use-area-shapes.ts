import { useQuery } from "@tanstack/react-query"
import { toAreaCollection } from "@web/components/features/map/map-data.ts"
import type { AreaMode } from "@web/components/features/map/map-types.ts"
import {
	AREA_PROFILE,
	areaListQueryOptions,
	type MapAreas,
	mapAreasQueryOptions,
} from "@web/libs/api"
import { EMPTY_SHAPES, toAreaShapes } from "./shape-model.ts"
import { type ShapesView, toShapesView } from "./shape-view.ts"

const NO_AREAS: readonly never[] = []

const toShapes = (areas: MapAreas) => toAreaShapes(toAreaCollection(areas))

export function useAreaShapes(mode: AreaMode, ranks: number): ShapesView {
	const profile = mode === "makan" ? AREA_PROFILE.eatery : AREA_PROFILE.coffee
	const shapes = useQuery({ ...mapAreasQueryOptions(), select: toShapes }).data
	const areas = useQuery(areaListQueryOptions(profile)).data
	return toShapesView(shapes ?? EMPTY_SHAPES, areas ?? NO_AREAS, mode, ranks)
}

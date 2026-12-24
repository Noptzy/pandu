import { classOfRank, toAreaClass } from "@web/components/features/map/area-class.ts"
import type { AreaClass, AreaMode } from "@web/components/features/map/map-types.ts"
import type { AreaSummary } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import type { AreaShape, AreaShapeSet } from "./shape-model.ts"

export type ShapeView = AreaShape & {
	readonly ramp: AreaClass | null
	readonly title: string
}

export type ShapeMark = {
	readonly id: number
	readonly rank: number
	readonly transform: string
}

export type ShapesView = {
	readonly viewBox: string
	readonly shapes: readonly ShapeView[]
	readonly marks: readonly ShapeMark[]
}

function rankIn(area: AreaSummary, mode: AreaMode): number {
	return mode === "sebaran" ? area.densityRank : area.rank
}

function rampIn(area: AreaSummary, mode: AreaMode): AreaClass {
	return mode === "sebaran" ? classOfRank(area.densityRank) : toAreaClass(area.scoreClass)
}

function titleIn(area: AreaSummary, mode: AreaMode): string {
	return mode === "sebaran"
		? `${area.name}, ${formatWhole(area.densityPerKm2)} titik per km²`
		: `${area.name}, skor ${formatWhole(area.score)}`
}

export function topAreas(
	areas: readonly AreaSummary[],
	count: number,
	mode: AreaMode = "kopi",
): readonly AreaSummary[] {
	return [...areas].sort((a, b) => rankIn(a, mode) - rankIn(b, mode)).slice(0, count)
}

export function toShapesView(
	set: AreaShapeSet,
	areas: readonly AreaSummary[],
	mode: AreaMode,
	ranks: number,
): ShapesView {
	const known = new Map(areas.map((area) => [area.id, area]))
	const places = new Map(set.shapes.map((shape) => [shape.id, shape]))
	return {
		viewBox: set.viewBox,
		shapes: set.shapes.map((shape) => {
			const area = known.get(shape.id)
			return {
				...shape,
				ramp: area ? rampIn(area, mode) : null,
				title: area ? titleIn(area, mode) : shape.name,
			}
		}),
		marks: topAreas(areas, ranks, mode).flatMap((area, index) => {
			const place = places.get(area.id)
			if (!place) return []
			const transform = `translate(${place.x.toFixed(1)} ${place.y.toFixed(1)})`
			return [{ id: area.id, rank: index + 1, transform }]
		}),
	}
}

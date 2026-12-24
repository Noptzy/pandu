import {
	geometryBounds,
	largestOuterRing,
	ringCentroid,
	unionBounds,
} from "@web/components/features/map/map-geometry.ts"
import type { AreaCollection, Bounds, Position } from "@web/components/features/map/map-types.ts"

export type AreaShape = {
	readonly id: number
	readonly name: string
	readonly path: string
	readonly x: number
	readonly y: number
}

export type AreaShapeSet = {
	readonly viewBox: string
	readonly shapes: readonly AreaShape[]
}

type Geometry = AreaCollection["features"][number]["geometry"]
type Project = (position: Position) => Position

const WIDTH = 1000
const PADDING = 12
const HALF_TURN = 180

export const EMPTY_SHAPES: AreaShapeSet = { viewBox: "-12 -12 1024 695", shapes: [] }

function projection(bounds: Bounds): { project: Project; height: number } {
	const [west, south, east, north] = bounds
	const squeeze = Math.cos((((south + north) / 2) * Math.PI) / HALF_TURN)
	const scale = WIDTH / ((east - west) * squeeze)
	return {
		project: ([x, y]) => [(x - west) * squeeze * scale, (north - y) * scale],
		height: Math.round((north - south) * scale),
	}
}

function toPath(geometry: Geometry, project: Project): string {
	const rings = geometry.type === "Polygon" ? geometry.coordinates : geometry.coordinates.flat()
	return rings
		.map((ring) => {
			const points = ring.map((position) =>
				project(position)
					.map((value) => value.toFixed(1))
					.join(" "),
			)
			return `M${points.join("L")}Z`
		})
		.join("")
}

export function toAreaShapes(areas: AreaCollection): AreaShapeSet {
	const bounds = unionBounds(
		areas.features.flatMap((feature) => {
			const box = geometryBounds(feature.geometry)
			return box ? [box] : []
		}),
	)
	if (!bounds) return EMPTY_SHAPES
	const { project, height } = projection(bounds)
	return {
		viewBox: `${-PADDING} ${-PADDING} ${WIDTH + PADDING * 2} ${height + PADDING * 2}`,
		shapes: areas.features.map((feature) => {
			const ring = largestOuterRing(feature.geometry) ?? []
			const [x, y] = project(ringCentroid(ring))
			const { id, name } = feature.properties
			return { id, name, path: toPath(feature.geometry, project), x, y }
		}),
	}
}

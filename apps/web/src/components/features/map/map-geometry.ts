import type { AreaCollection, AreaGeometry, AreaSpot, Bounds, Position } from "./map-types.ts"

function* edges(ring: readonly Position[]): Generator<[Position, Position]> {
	for (let index = 0; index < ring.length; index++) {
		const current = ring[index]
		const previous = ring[(index + ring.length - 1) % ring.length]
		if (current && previous) yield [previous, current]
	}
}

export function ringArea(ring: readonly Position[]): number {
	let sum = 0
	for (const [previous, current] of edges(ring)) {
		sum += (previous[0] + current[0]) * (previous[1] - current[1])
	}
	return Math.abs(sum / 2)
}

function vertexAverage(ring: readonly Position[]): Position {
	if (ring.length === 0) return [0, 0]
	const total = ring.reduce<Position>(
		(sum, point) => [sum[0] + point[0], sum[1] + point[1]],
		[0, 0],
	)
	return [total[0] / ring.length, total[1] / ring.length]
}

export function ringCentroid(ring: readonly Position[]): Position {
	let x = 0
	let y = 0
	let twiceArea = 0
	for (const [previous, current] of edges(ring)) {
		const cross = previous[0] * current[1] - current[0] * previous[1]
		x += (previous[0] + current[0]) * cross
		y += (previous[1] + current[1]) * cross
		twiceArea += cross
	}
	if (twiceArea === 0) return vertexAverage(ring)
	return [x / (3 * twiceArea), y / (3 * twiceArea)]
}

function outerRings(geometry: AreaGeometry): Position[][] {
	const rings =
		geometry.type === "Polygon"
			? [geometry.coordinates[0]]
			: geometry.coordinates.map((polygon) => polygon[0])
	return rings.filter((ring): ring is Position[] => ring !== undefined && ring.length > 0)
}

export function largestOuterRing(geometry: AreaGeometry): Position[] | null {
	const largest = outerRings(geometry).sort((a, b) => ringArea(b) - ringArea(a))[0]
	return largest ?? null
}

function allPositions(geometry: AreaGeometry): Position[] {
	return geometry.type === "Polygon" ? geometry.coordinates.flat() : geometry.coordinates.flat(2)
}

export function geometryBounds(geometry: AreaGeometry): Bounds | null {
	const positions = allPositions(geometry)
	if (positions.length === 0) return null
	return positions.reduce<Bounds>(
		(box, [x, y]) => [
			Math.min(box[0], x),
			Math.min(box[1], y),
			Math.max(box[2], x),
			Math.max(box[3], y),
		],
		[Infinity, Infinity, -Infinity, -Infinity],
	)
}

export function unionBounds(list: readonly Bounds[]): Bounds | null {
	const [first, ...rest] = list
	if (!first) return null
	return rest.reduce<Bounds>(
		(box, next) => [
			Math.min(box[0], next[0]),
			Math.min(box[1], next[1]),
			Math.max(box[2], next[2]),
			Math.max(box[3], next[3]),
		],
		first,
	)
}

export function toCorners(bounds: Bounds): [Position, Position] {
	return [
		[bounds[0], bounds[1]],
		[bounds[2], bounds[3]],
	]
}

export function indexAreas(areas: AreaCollection): ReadonlyMap<number, AreaSpot> {
	const spots = new Map<number, AreaSpot>()
	for (const feature of areas.features) {
		const bounds = geometryBounds(feature.geometry)
		const ring = largestOuterRing(feature.geometry)
		if (!bounds || !ring) continue
		const { id, name } = feature.properties
		spots.set(id, { id, name, bounds, center: ringCentroid(ring) })
	}
	return spots
}

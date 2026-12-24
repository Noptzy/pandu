import type {
	AreaCollection,
	AreaMetric,
	AreaMetrics,
	FnbCollection,
	PullerCollection,
} from "@web/components/features/map"
import type { AreaSummary, MapAreaFeature, MapAreas, MapPoint, MapPoints } from "@web/libs/api"
import { classOfRank, toAreaClass } from "./area-class.ts"

type AreaFeature = AreaCollection["features"][number]
type AreaGeometry = AreaFeature["geometry"]
type Position = Extract<AreaGeometry, { type: "Polygon" }>["coordinates"][number][number]
type PointKind = MapPoint["properties"]["kind"]
type FnbFeature = FnbCollection["features"][number]
type PullerFeature = PullerCollection["features"][number]

export type PetaPoints = { fnb: FnbCollection; pullers: PullerCollection }

function toRing(ring: readonly (readonly number[])[]): Position[] {
	return ring.flatMap((point): Position[] => {
		const [x, y] = point
		return typeof x === "number" && typeof y === "number" ? [[x, y]] : []
	})
}

function toGeometry(geometry: MapAreaFeature["geometry"]): AreaGeometry {
	if (geometry.type === "Polygon") {
		return { type: "Polygon", coordinates: geometry.coordinates.map(toRing) }
	}
	return {
		type: "MultiPolygon",
		coordinates: geometry.coordinates.map((polygon) => polygon.map(toRing)),
	}
}

export function toAreaCollection(areas: MapAreas): AreaCollection {
	return {
		type: "FeatureCollection",
		features: areas.features.map((feature) => ({
			type: "Feature",
			properties: { id: feature.properties.id, name: feature.properties.name },
			geometry: toGeometry(feature.geometry),
		})),
	}
}

function isFnbKind(kind: PointKind): kind is FnbFeature["properties"]["category"] {
	return kind === "cafe" || kind === "restaurant" || kind === "snack"
}

function isPullerKind(kind: PointKind): kind is PullerFeature["properties"]["kind"] {
	return kind === "campus" || kind === "office" || kind === "mall" || kind === "school"
}

export function toPointCollections(points: MapPoints): PetaPoints {
	const fnb: FnbFeature[] = []
	const pullers: PullerFeature[] = []
	for (const feature of points.features) {
		const [x, y] = feature.geometry.coordinates
		if (typeof x !== "number" || typeof y !== "number") continue
		const geometry = { type: "Point" as const, coordinates: [x, y] satisfies Position }
		const { kind, layer, name } = feature.properties
		if (layer === "fnb" && isFnbKind(kind)) {
			fnb.push({ type: "Feature", properties: { category: kind, name }, geometry })
		} else if (layer === "crowd_puller" && isPullerKind(kind)) {
			pullers.push({ type: "Feature", properties: { kind, name }, geometry })
		}
	}
	return {
		fnb: { type: "FeatureCollection", features: fnb },
		pullers: { type: "FeatureCollection", features: pullers },
	}
}

export function countFnbPoints(points: MapPoints): number {
	return points.features.filter((feature) => feature.properties.layer === "fnb").length
}

export function countAreas(areas: MapAreas): number {
	return areas.features.length
}

function metricsBy(
	summaries: readonly AreaSummary[],
	read: (summary: AreaSummary) => AreaMetric,
): Record<number, AreaMetric> {
	return Object.fromEntries(summaries.map((summary) => [summary.id, read(summary)]))
}

export function toMetrics(
	coffee: readonly AreaSummary[],
	eatery: readonly AreaSummary[],
): AreaMetrics {
	const byScore = (summary: AreaSummary): AreaMetric => ({
		level: toAreaClass(summary.scoreClass),
		value: summary.score,
		rank: summary.rank,
	})
	const byDensity = (summary: AreaSummary): AreaMetric => ({
		level: classOfRank(summary.densityRank),
		value: summary.densityPerKm2,
		rank: summary.densityRank,
	})
	return {
		kopi: metricsBy(coffee, byScore),
		makan: metricsBy(eatery, byScore),
		sebaran: metricsBy(coffee, byDensity),
	}
}

export function combineMetrics(results: readonly { data: readonly AreaSummary[] }[]): AreaMetrics {
	const [coffee, eatery] = results
	return toMetrics(coffee?.data ?? [], eatery?.data ?? [])
}

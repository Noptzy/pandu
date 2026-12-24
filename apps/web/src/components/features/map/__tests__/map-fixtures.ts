import type {
	AreaClass,
	AreaCollection,
	AreaMapOptions,
	AreaMetrics,
	FnbCollection,
	Position,
	PullerCollection,
} from "../map-types.ts"

export function square(x: number, y: number, size = 1): Position[][] {
	return [
		[
			[x, y],
			[x + size, y],
			[x + size, y + size],
			[x, y + size],
			[x, y],
		],
	]
}

export const areas: AreaCollection = {
	type: "FeatureCollection",
	features: Array.from({ length: 7 }, (_, id) => ({
		type: "Feature" as const,
		properties: { id, name: `Area ${id}` },
		geometry: { type: "Polygon" as const, coordinates: square(107 + id * 2, -7) },
	})),
}

function modeMetrics(rankOf: (id: number) => number): AreaMetrics["kopi"] {
	return Object.fromEntries(
		areas.features.map(({ properties }) => {
			const rank = rankOf(properties.id)
			return [
				properties.id,
				{ level: Math.max(0, 4 - Math.floor((rank - 1) / 2)) as AreaClass, value: 90 - rank, rank },
			]
		}),
	)
}

export const metrics: AreaMetrics = {
	kopi: modeMetrics((id) => id + 1),
	makan: modeMetrics((id) => areas.features.length - id),
	sebaran: modeMetrics((id) => id + 1),
}

export const fnb: FnbCollection = {
	type: "FeatureCollection",
	features: [
		{
			type: "Feature",
			properties: { category: "cafe", name: "Kopi Satu" },
			geometry: { type: "Point", coordinates: [107.1, -6.9] },
		},
	],
}

export const pullers: PullerCollection = {
	type: "FeatureCollection",
	features: [
		{
			type: "Feature",
			properties: { kind: "campus", name: "Kampus Satu" },
			geometry: { type: "Point", coordinates: [107.2, -6.9] },
		},
	],
}

export function options(overrides: Partial<AreaMapOptions> = {}): AreaMapOptions {
	return { areas, metrics, fnb, pullers, mode: "kopi", ...overrides }
}

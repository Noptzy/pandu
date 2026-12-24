import type { AreaComparison, AreaDetail, AreaSummary, MapAreas, MapPoints } from "@web/libs/api"

export const KIARACONDONG: AreaSummary = {
	id: 15,
	name: "Kiaracondong",
	score: 70,
	rank: 1,
	scoreClass: 4,
	verdict: "promising",
	verdictLabel: "Potensial",
	densityPerKm2: 15,
	densityRank: 19,
	areaKm2: 5.67,
	counts: { cafe: 29, restaurant: 45, snack: 12, total: 86 },
}

export const COBLONG: AreaSummary = {
	id: 1,
	name: "Coblong",
	score: 54,
	rank: 12,
	scoreClass: 2,
	verdict: "needs_field_check",
	verdictLabel: "Perlu cek lapangan",
	densityPerKm2: 105,
	densityRank: 3,
	areaKm2: 7.19,
	counts: { cafe: 223, restaurant: 475, snack: 60, total: 758 },
}

export const CIDADAP: AreaSummary = {
	id: 7,
	name: "Cidadap",
	score: 28,
	rank: 30,
	scoreClass: 0,
	verdict: "not_promising",
	verdictLabel: "Kurang potensial",
	densityPerKm2: 22,
	densityRank: 17,
	areaKm2: 7.7,
	counts: { cafe: 55, restaurant: 107, snack: 9, total: 171 },
}

export const AREA_SUMMARIES: AreaSummary[] = [KIARACONDONG, COBLONG, CIDADAP]

export const KIARACONDONG_DETAIL: AreaDetail = {
	...KIARACONDONG,
	population: 133548,
	confidence: "Tinggi",
	factors: [
		{ key: "demand", code: "D", label: "Permintaan", value: 93, weight: 20, contribution: 18.62 },
		{ key: "competition", code: "K", label: "Persaingan", value: 10, weight: 20, contribution: 2 },
	],
	competitors: 37,
	competitorsCertain: 28,
	potentialCustomers: 108451,
	reasons: ["Calon pelanggan sekitar 108.451 orang."],
	risks: ["Persaingan lemah: 28 pesaing terpetakan."],
}

export const COBLONG_DETAIL: AreaDetail = {
	...COBLONG,
	population: 118834,
	confidence: "Tinggi",
	factors: KIARACONDONG_DETAIL.factors,
	competitors: 263,
	competitorsCertain: 223,
	potentialCustomers: 96890,
	reasons: ["Pembangkit kunjungan: 20 kampus dan 150 kantor."],
	risks: ["Persaingan lemah: 223 pesaing terpetakan."],
}

export const AREA_COMPARISON: AreaComparison = {
	profile: "coffee",
	areas: [KIARACONDONG_DETAIL, COBLONG_DETAIL],
	winner: { id: 15, name: "Kiaracondong", score: 70 },
	strongest: { key: "demand", code: "D", label: "Permintaan", value: 93 },
	weakest: { key: "competition", code: "K", label: "Persaingan", value: 10 },
	summary: "Kiaracondong unggul dengan skor 70.",
}

export const MAP_POINTS: MapPoints = {
	type: "FeatureCollection",
	features: [
		{
			type: "Feature",
			geometry: { type: "Point", coordinates: [107.58116, -6.88694] },
			properties: { kind: "restaurant", layer: "fnb", name: "Terazza" },
		},
		{
			type: "Feature",
			geometry: { type: "Point", coordinates: [107.61453, -6.91474] },
			properties: { kind: "school", layer: "crowd_puller", name: "SMPN 5" },
		},
	],
}

export const MAP_AREAS: MapAreas = {
	type: "FeatureCollection",
	features: [
		{
			type: "Feature",
			id: 15,
			geometry: {
				type: "Polygon",
				coordinates: [
					[
						[107.6, -6.9],
						[107.7, -6.9],
						[107.7, -6.95],
						[107.6, -6.9],
					],
				],
			},
			properties: { id: 15, name: "Kiaracondong" },
		},
	],
}

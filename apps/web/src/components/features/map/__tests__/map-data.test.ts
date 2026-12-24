import type { AreaSummary, MapAreas, MapPoints } from "@web/libs/api"
import { buildMapAreas, buildSummaries, pick } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import {
	combineMetrics,
	countAreas,
	countFnbPoints,
	toAreaCollection,
	toMetrics,
	toPointCollections,
} from "../map-data.ts"

const ring = [
	[107.6, -6.9],
	[107.7, -6.9],
	[107.6, -6.9],
]

function point(kind: string, layer: string, coordinates: number[]) {
	return {
		type: "Feature",
		geometry: { type: "Point", coordinates },
		properties: { kind, layer, name: "N" },
	}
}

function pointsOf(...features: ReturnType<typeof point>[]): MapPoints {
	return JSON.parse(JSON.stringify({ type: "FeatureCollection", features }))
}

describe("toAreaCollection", () => {
	it("menyalin poligon dengan id dan nama", () => {
		const result = toAreaCollection(buildMapAreas(2))
		expect(result.features).toHaveLength(2)
		expect(result.features[1]?.properties).toEqual({ id: 1, name: "Bojongloa Kaler" })
		expect(result.features[0]?.geometry.type).toBe("Polygon")
	})

	it("mendukung MultiPolygon", () => {
		const areas: MapAreas = JSON.parse(
			JSON.stringify({
				type: "FeatureCollection",
				features: [
					{
						type: "Feature",
						id: 4,
						properties: { id: 4, name: "Pulau" },
						geometry: { type: "MultiPolygon", coordinates: [[ring], [ring]] },
					},
				],
			}),
		)
		const geometry = toAreaCollection(areas).features[0]?.geometry
		expect(geometry?.type).toBe("MultiPolygon")
		expect(geometry?.coordinates).toHaveLength(2)
	})

	it("membuang titik rusak tanpa melempar galat", () => {
		const areas: MapAreas = JSON.parse(
			JSON.stringify({
				type: "FeatureCollection",
				features: [
					{
						type: "Feature",
						id: 0,
						properties: { id: 0, name: "A" },
						geometry: { type: "Polygon", coordinates: [[[1, 2], [3], [], [4, 5, 99]]] },
					},
				],
			}),
		)
		expect(toAreaCollection(areas).features[0]?.geometry.coordinates).toEqual([
			[
				[1, 2],
				[4, 5],
			],
		])
	})

	it("mengembalikan koleksi kosong untuk masukan kosong", () => {
		expect(toAreaCollection({ type: "FeatureCollection", features: [] }).features).toEqual([])
	})
})

describe("toPointCollections", () => {
	it("memisahkan titik F&B dari penarik keramaian", () => {
		const result = toPointCollections(
			pointsOf(
				point("cafe", "fnb", [107.5, -6.9]),
				point("snack", "fnb", [107.6, -6.9]),
				point("campus", "crowd_puller", [107.7, -6.9]),
			),
		)
		expect(result.fnb.features.map((feature) => feature.properties.category)).toEqual([
			"cafe",
			"snack",
		])
		expect(result.pullers.features.map((feature) => feature.properties.kind)).toEqual(["campus"])
	})

	it("membuang jenis yang tidak cocok dengan lapisannya", () => {
		const result = toPointCollections(
			pointsOf(
				point("campus", "fnb", [1, 2]),
				point("cafe", "crowd_puller", [1, 2]),
				point("zoo", "fnb", [1, 2]),
			),
		)
		expect(result.fnb.features).toEqual([])
		expect(result.pullers.features).toEqual([])
	})

	it("membuang titik tanpa koordinat lengkap", () => {
		const result = toPointCollections(pointsOf(point("cafe", "fnb", [1]), point("cafe", "fnb", [])))
		expect(result.fnb.features).toEqual([])
	})

	it("menangani 5000 titik sekaligus", () => {
		const many = pointsOf(
			...Array.from({ length: 5000 }, (_, i) => point("restaurant", "fnb", [107 + i / 1e5, -6.9])),
		)
		expect(toPointCollections(many).fnb.features).toHaveLength(5000)
	})

	it("mengembalikan dua koleksi kosong untuk masukan kosong", () => {
		const result = toPointCollections(pointsOf())
		expect(result.fnb.features).toEqual([])
		expect(result.pullers.features).toEqual([])
	})
})

describe("hitungan", () => {
	it("menghitung hanya titik F&B", () => {
		expect(
			countFnbPoints(pointsOf(point("cafe", "fnb", [1, 2]), point("mall", "crowd_puller", [1, 2]))),
		).toBe(1)
	})

	it("menghitung kecamatan", () => {
		expect(countAreas(buildMapAreas(30))).toBe(30)
		expect(countAreas(buildMapAreas(0))).toBe(0)
	})
})

describe("toMetrics", () => {
	const coffee = buildSummaries(30, "coffee")
	const eatery = buildSummaries(30, "eatery")

	it("memakai peringkat dan skor profil masing-masing untuk mode skor", () => {
		const metrics = toMetrics(coffee, eatery)
		expect(metrics.kopi[0]).toEqual({ level: 4, value: 89, rank: 1 })
		expect(metrics.makan[0]).toEqual({ level: 0, value: 60, rank: 30 })
	})

	it("memakai kepadatan dan peringkat kepadatan untuk mode sebaran", () => {
		const metrics = toMetrics(coffee, eatery)
		const sample = pick(coffee, 3)
		expect(metrics.sebaran[3]).toEqual({
			level: Math.max(0, 4 - Math.floor((sample.densityRank - 1) / 6)),
			value: sample.densityPerKm2,
			rank: sample.densityRank,
		})
	})

	it("menjepit kelas yang keluar rentang", () => {
		const odd: AreaSummary[] = [{ ...pick(coffee, 0), scoreClass: 9 }]
		expect(toMetrics(odd, odd).kopi[0]?.level).toBe(4)
	})

	it("menghasilkan peta kosong untuk daftar kosong", () => {
		expect(toMetrics([], [])).toEqual({ kopi: {}, makan: {}, sebaran: {} })
	})
})

describe("combineMetrics", () => {
	it("menggabungkan dua hasil kueri", () => {
		const metrics = combineMetrics([
			{ data: buildSummaries(3, "coffee") },
			{ data: buildSummaries(3, "eatery") },
		])
		expect(Object.keys(metrics.kopi)).toHaveLength(3)
	})

	it("tetap aman bila hasil belum lengkap", () => {
		expect(combineMetrics([])).toEqual({ kopi: {}, makan: {}, sebaran: {} })
	})
})

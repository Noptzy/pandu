import { describe, expect, it } from "vitest"
import {
	geometryBounds,
	indexAreas,
	largestOuterRing,
	ringArea,
	ringCentroid,
	toCorners,
	unionBounds,
} from "../map-geometry.ts"
import type { AreaCollection, AreaGeometry, Position } from "../map-types.ts"
import { square } from "./map-fixtures.ts"
import { ringContains } from "./ring-contains.ts"

const L_SHAPE: Position[] = [
	[0, 0],
	[2, 0],
	[2, 1],
	[1, 1],
	[1, 2],
	[0, 2],
]

describe("ringArea", () => {
	it("menghitung luas persegi satuan", () => {
		expect(ringArea(square(0, 0)[0] as Position[])).toBe(1)
	})

	it("tidak bergantung arah putaran", () => {
		expect(ringArea([...L_SHAPE].reverse())).toBe(ringArea(L_SHAPE))
	})

	it("bernilai nol untuk cincin kosong atau garis lurus", () => {
		expect(ringArea([])).toBe(0)
		expect(
			ringArea([
				[0, 0],
				[1, 1],
				[2, 2],
			]),
		).toBe(0)
	})
})

describe("ringCentroid", () => {
	it("berada di tengah persegi", () => {
		expect(ringCentroid(square(2, 4, 2)[0] as Position[])).toEqual([3, 5])
	})

	it("memakai luas bertanda pada poligon cekung bentuk L", () => {
		const [x, y] = ringCentroid(L_SHAPE)
		expect(x).toBeCloseTo(5 / 6, 10)
		expect(y).toBeCloseTo(5 / 6, 10)
		expect(ringContains(L_SHAPE, [x, y])).toBe(true)
	})

	it("sama untuk putaran searah maupun berlawanan jarum jam", () => {
		const [x, y] = ringCentroid([...L_SHAPE].reverse())
		expect(x).toBeCloseTo(5 / 6, 10)
		expect(y).toBeCloseTo(5 / 6, 10)
	})

	it("memakai rata-rata titik bila luasnya nol", () => {
		expect(
			ringCentroid([
				[0, 0],
				[2, 2],
				[4, 4],
			]),
		).toEqual([2, 2])
	})

	it("mengembalikan titik asal untuk cincin kosong", () => {
		expect(ringCentroid([])).toEqual([0, 0])
	})
})

describe("largestOuterRing", () => {
	it("mengambil cincin luar poligon", () => {
		const geometry: AreaGeometry = { type: "Polygon", coordinates: square(0, 0) }
		expect(largestOuterRing(geometry)).toEqual(square(0, 0)[0])
	})

	it("memilih poligon terluas pada MultiPolygon", () => {
		const geometry: AreaGeometry = {
			type: "MultiPolygon",
			coordinates: [square(0, 0), square(10, 10, 3), square(20, 20, 2)],
		}
		expect(largestOuterRing(geometry)).toEqual(square(10, 10, 3)[0])
	})

	it("mengembalikan null bila tidak ada koordinat", () => {
		expect(largestOuterRing({ type: "Polygon", coordinates: [] })).toBeNull()
		expect(largestOuterRing({ type: "MultiPolygon", coordinates: [] })).toBeNull()
		expect(largestOuterRing({ type: "Polygon", coordinates: [[]] })).toBeNull()
	})
})

describe("geometryBounds", () => {
	it("menghitung kotak batas poligon", () => {
		expect(geometryBounds({ type: "Polygon", coordinates: [L_SHAPE] })).toEqual([0, 0, 2, 2])
	})

	it("mencakup semua poligon pada MultiPolygon", () => {
		const geometry: AreaGeometry = {
			type: "MultiPolygon",
			coordinates: [square(-1, -2), square(5, 6, 2)],
		}
		expect(geometryBounds(geometry)).toEqual([-1, -2, 7, 8])
	})

	it("mengembalikan null untuk geometri kosong", () => {
		expect(geometryBounds({ type: "Polygon", coordinates: [] })).toBeNull()
		expect(geometryBounds({ type: "MultiPolygon", coordinates: [] })).toBeNull()
	})
})

describe("unionBounds", () => {
	it("menggabungkan beberapa kotak", () => {
		expect(
			unionBounds([
				[0, 0, 1, 1],
				[-2, 3, 0.5, 4],
				[0.2, -1, 5, 0.3],
			]),
		).toEqual([-2, -1, 5, 4])
	})

	it("mengembalikan kotak yang sama bila hanya satu", () => {
		expect(unionBounds([[1, 2, 3, 4]])).toEqual([1, 2, 3, 4])
	})

	it("mengembalikan null untuk masukan kosong", () => {
		expect(unionBounds([])).toBeNull()
	})
})

describe("toCorners", () => {
	it("mengubah kotak menjadi dua sudut barat daya dan timur laut", () => {
		expect(toCorners([1, 2, 3, 4])).toEqual([
			[1, 2],
			[3, 4],
		])
	})
})

describe("indexAreas", () => {
	it("mengindeks area menurut id dengan kotak dan titik tengah", () => {
		const areas: AreaCollection = {
			type: "FeatureCollection",
			features: [
				{
					type: "Feature",
					properties: { id: 4, name: "Coblong" },
					geometry: { type: "Polygon", coordinates: square(0, 0, 2) },
				},
			],
		}
		const spot = indexAreas(areas).get(4)
		expect(spot).toEqual({ id: 4, name: "Coblong", bounds: [0, 0, 2, 2], center: [1, 1] })
	})

	it("melewati area tanpa geometri dan menerima koleksi kosong", () => {
		const empty: AreaCollection = {
			type: "FeatureCollection",
			features: [
				{
					type: "Feature",
					properties: { id: 1, name: "Kosong" },
					geometry: { type: "Polygon", coordinates: [] },
				},
			],
		}
		expect(indexAreas(empty).size).toBe(0)
		expect(indexAreas({ type: "FeatureCollection", features: [] }).size).toBe(0)
	})
})

import { describe, expect, it } from "vitest"
import { areaIdFilter, fillColor, fnbFilter, pullerFilter } from "../map-layers.ts"
import { DEFAULT_LAYERS } from "../map-types.ts"
import { haystack, layersWith, tokens } from "./layer-harness.ts"

describe("fillColor", () => {
	it("memakai variabel skor yang sesuai untuk kelas 0 sampai 4", () => {
		expect(fillColor("kopi", tokens)).toEqual([
			"match",
			["get", "kopi"],
			0,
			"v--score-0",
			1,
			"v--score-1",
			2,
			"v--score-2",
			3,
			"v--score-3",
			"v--score-4",
		])
	})

	it("membaca properti sesuai mode", () => {
		expect(fillColor("makan", tokens)[1]).toEqual(["get", "makan"])
		expect(fillColor("sebaran", tokens)[1]).toEqual(["get", "sebaran"])
	})
})

describe("areaIdFilter", () => {
	it("menyaring id yang diberikan", () => {
		expect(areaIdFilter([3, 5])).toEqual(["in", ["get", "id"], ["literal", [3, 5]]])
	})

	it("memakai id yang tidak mungkin ada bila daftar kosong", () => {
		expect(areaIdFilter([])).toEqual(["in", ["get", "id"], ["literal", [-1]]])
	})

	it("tidak mengubah daftar masukan", () => {
		const ids = [1]
		const filter = areaIdFilter(ids) as [string, unknown, [string, number[]]]
		filter[2][1].push(9)
		expect(ids).toEqual([1])
	})
})

describe("fnbFilter", () => {
	it("hanya memuat kategori yang menyala", () => {
		expect(fnbFilter(DEFAULT_LAYERS)).toEqual([
			"in",
			["get", "category"],
			["literal", ["cafe", "restaurant", "snack"]],
		])
		expect(haystack(fnbFilter(layersWith({ resto: false })))).toEqual([
			"literal",
			["cafe", "snack"],
		])
		expect(haystack(fnbFilter(layersWith({ kafe: false, kudapan: false })))).toEqual([
			"literal",
			["restaurant"],
		])
	})

	it("tidak meloloskan apa pun bila semua kategori mati", () => {
		const off = layersWith({ kafe: false, resto: false, kudapan: false })
		expect(haystack(fnbFilter(off))).toEqual(["literal", [""]])
	})

	it("tidak terpengaruh lapisan penarik", () => {
		expect(haystack(fnbFilter(layersWith({ kampus: true, mal: true })))).toEqual([
			"literal",
			["cafe", "restaurant", "snack"],
		])
	})
})

describe("pullerFilter", () => {
	it("kosong secara bawaan karena semua penarik mati", () => {
		expect(pullerFilter(DEFAULT_LAYERS)).toEqual(["in", ["get", "kind"], ["literal", [""]]])
	})

	it("memuat jenis penarik yang menyala", () => {
		const on = layersWith({ kampus: true, kantor: true, mal: true, sekolah: true })
		expect(haystack(pullerFilter(on))).toEqual(["literal", ["campus", "office", "mall", "school"]])
		expect(haystack(pullerFilter(layersWith({ sekolah: true })))).toEqual(["literal", ["school"]])
	})
})

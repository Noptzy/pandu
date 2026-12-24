import { AREA_SUMMARIES } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toAreaShapes } from "../shape-model.ts"
import { topAreas, toShapesView } from "../shape-view.ts"
import { TWO_AREAS } from "./shape-fixtures.ts"

const SHAPES = toAreaShapes(TWO_AREAS)

describe("topAreas", () => {
	it("mengurutkan menurut peringkat skor tanpa mengubah daftar asal", () => {
		const before = [...AREA_SUMMARIES]
		const ranks = topAreas(AREA_SUMMARIES, 2).map((area) => area.rank)
		expect(ranks).toEqual([...ranks].sort((a, b) => a - b))
		expect(AREA_SUMMARIES).toEqual(before)
	})

	it("mengurutkan menurut kepadatan di mode sebaran", () => {
		const ranks = topAreas(AREA_SUMMARIES, 3, "sebaran").map((area) => area.densityRank)
		expect(ranks).toEqual([...ranks].sort((a, b) => a - b))
	})

	it("aman untuk daftar kosong", () => {
		expect(topAreas([], 3)).toEqual([])
	})
})

describe("toShapesView", () => {
	it("memberi warna dan keterangan skor tiap wilayah", () => {
		const view = toShapesView(SHAPES, AREA_SUMMARIES, "kopi", 0)
		expect(view.shapes[0]?.title).toMatch(/^Kiaracondong, skor \d+$/)
		expect(view.shapes[0]?.ramp).not.toBeNull()
		expect(view.marks).toEqual([])
	})

	it("menyebut kepadatan di mode sebaran", () => {
		expect(toShapesView(SHAPES, AREA_SUMMARIES, "sebaran", 0).shapes[0]?.title).toContain(
			"titik per km²",
		)
	})

	it("membiarkan wilayah tanpa warna saat skornya belum datang", () => {
		const view = toShapesView(SHAPES, [], "kopi", 3)
		expect(view.shapes.map((shape) => shape.ramp)).toEqual([null, null])
		expect(view.shapes[0]?.title).toBe("Kiaracondong")
		expect(view.marks).toEqual([])
	})

	it("hanya menandai peringkat yang wilayahnya ada di peta", () => {
		const view = toShapesView(SHAPES, AREA_SUMMARIES, "kopi", 3)
		expect(view.marks).toHaveLength(2)
		expect(view.marks[0]).toMatchObject({ id: 15, rank: 1 })
	})
})

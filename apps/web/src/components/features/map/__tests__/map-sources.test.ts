import type { Map as MapLibreMap } from "maplibre-gl"
import { beforeEach, describe, expect, it } from "vitest"
import { indexAreas } from "../map-geometry.ts"
import {
	addDataSources,
	areaSourceData,
	labelSourceData,
	refreshDataSources,
	SOURCE_ID,
} from "../map-sources.ts"
import { FakeMap, resetFakes } from "./fake-maplibre.ts"
import { areas, fnb, metrics, pullers } from "./map-fixtures.ts"

const spots = indexAreas(areas)
const data = { areas, metrics, fnb, pullers, spots }

function newMap(withGlyphs = true) {
	const map = new FakeMap({})
	map.glyphs = withGlyphs ? "glyphs" : undefined
	return map
}

beforeEach(resetFakes)

describe("areaSourceData", () => {
	it("menyematkan kelas tiap mode pada properti area", () => {
		const first = areaSourceData(areas, metrics).features[0]
		expect(first?.properties).toMatchObject({
			id: 0,
			name: "Area 0",
			kopi: metrics.kopi[0]?.level,
			makan: metrics.makan[0]?.level,
			sebaran: metrics.sebaran[0]?.level,
		})
	})

	it("memakai kelas 0 bila area tidak punya nilai", () => {
		const empty = { kopi: {}, makan: {}, sebaran: {} }
		const first = areaSourceData(areas, empty).features[0]
		expect(first?.properties).toMatchObject({ kopi: 0, makan: 0, sebaran: 0 })
	})

	it("tidak mengubah data masukan dan menerima koleksi kosong", () => {
		areaSourceData(areas, metrics)
		expect(areas.features[0]?.properties).toEqual({ id: 0, name: "Area 0" })
		expect(areaSourceData({ type: "FeatureCollection", features: [] }, metrics).features).toEqual(
			[],
		)
	})
})

describe("labelSourceData", () => {
	it("membuat satu titik label per area di titik tengahnya", () => {
		const labels = labelSourceData(spots)
		expect(labels.features).toHaveLength(7)
		expect(labels.features[0]).toMatchObject({
			properties: { name: "Area 0" },
			geometry: { type: "Point", coordinates: [107.5, -6.5] },
		})
	})

	it("kosong bila tidak ada area", () => {
		expect(labelSourceData(new Map()).features).toEqual([])
	})
})

describe("addDataSources", () => {
	it("menambah sumber area, titik, penarik, dan label bila ada glyphs", () => {
		const map = newMap()
		addDataSources(map as unknown as MapLibreMap, data)
		expect([...map.sources.keys()]).toEqual([
			SOURCE_ID.areas,
			SOURCE_ID.fnb,
			SOURCE_ID.pullers,
			SOURCE_ID.labels,
		])
	})

	it("melewati sumber label bila gaya tidak punya glyphs", () => {
		const map = newMap(false)
		addDataSources(map as unknown as MapLibreMap, data)
		expect(map.sources.has(SOURCE_ID.labels)).toBe(false)
		expect(map.sources.size).toBe(3)
	})
})

describe("refreshDataSources", () => {
	it("memperbarui setiap sumber yang ada", () => {
		const map = newMap()
		addDataSources(map as unknown as MapLibreMap, data)
		refreshDataSources(map as unknown as MapLibreMap, data)
		for (const source of map.sources.values()) expect(source.setData).toHaveBeenCalledTimes(1)
	})

	it("tidak gagal bila sumber belum ada", () => {
		const map = newMap()
		expect(() => refreshDataSources(map as unknown as MapLibreMap, data)).not.toThrow()
	})
})

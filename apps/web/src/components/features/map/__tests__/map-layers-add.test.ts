import type { Map as MapLibreMap } from "maplibre-gl"
import { beforeEach, describe, expect, it } from "vitest"
import {
	addAreaLayers,
	areaIdFilter,
	fillColor,
	fnbFilter,
	LAYER_ID,
	pullerFilter,
} from "../map-layers.ts"
import { SOURCE_ID } from "../map-sources.ts"
import { FakeMap, resetFakes } from "./fake-maplibre.ts"
import { context, layerOf, layersWith, tokens } from "./layer-harness.ts"

beforeEach(resetFakes)

describe("addAreaLayers", () => {
	it("menambah tiga sumber, label, dan delapan lapisan berurutan", () => {
		const map = new FakeMap({})
		expect(addAreaLayers(map as unknown as MapLibreMap, context())).toBe(true)
		expect([...map.sources.keys()]).toEqual([
			SOURCE_ID.areas,
			SOURCE_ID.fnb,
			SOURCE_ID.pullers,
			SOURCE_ID.labels,
		])
		expect([...map.layers.keys()]).toEqual([
			LAYER_ID.fill,
			LAYER_ID.hover,
			LAYER_ID.mark,
			LAYER_ID.selectCase,
			LAYER_ID.select,
			LAYER_ID.pullers,
			LAYER_ID.fnb,
			LAYER_ID.label,
		])
	})

	it("menaruh poligon di bawah lapisan simbol pertama", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context())
		const insertedBefore = (id: string) =>
			map.addLayer.mock.calls.find(([spec]) => spec.id === id)?.[1]
		expect(insertedBefore(LAYER_ID.fill)).toBe("place-label")
		expect(insertedBefore(LAYER_ID.hover)).toBeUndefined()
		expect(insertedBefore(LAYER_ID.fnb)).toBeUndefined()
	})

	it("mewarnai poligon dengan variabel skor", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context({ mode: "makan" }))
		expect(layerOf(map, LAYER_ID.fill).paint["fill-color"]).toEqual(fillColor("makan", tokens))
		expect(layerOf(map, LAYER_ID.fill).paint["fill-opacity"]).toEqual([
			"interpolate",
			["linear"],
			["zoom"],
			11,
			0.8,
			13,
			0.62,
			15,
			0.4,
			17,
			0.2,
		])
	})

	it("memulihkan pilihan, penanda huruf, dan filter lapisan dari keadaan", () => {
		const map = new FakeMap({})
		const layers = layersWith({ kafe: false, sekolah: true })
		addAreaLayers(map as unknown as MapLibreMap, context({ selected: 4, letters: [1, 2], layers }))
		expect(layerOf(map, LAYER_ID.select).filter).toEqual(areaIdFilter([4]))
		expect(layerOf(map, LAYER_ID.selectCase).filter).toEqual(areaIdFilter([4]))
		expect(layerOf(map, LAYER_ID.mark).filter).toEqual(areaIdFilter([1, 2]))
		expect(layerOf(map, LAYER_ID.hover).filter).toEqual(areaIdFilter([]))
		expect(layerOf(map, LAYER_ID.fnb).filter).toEqual(fnbFilter(layers))
		expect(layerOf(map, LAYER_ID.pullers).filter).toEqual(pullerFilter(layers))
	})

	it("mengosongkan sorotan bila tidak ada pilihan", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context())
		expect(layerOf(map, LAYER_ID.select).filter).toEqual(areaIdFilter([]))
	})

	it("memberi titik F&B warna dan garis tepi sesuai kategori", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context())
		const paint = layerOf(map, LAYER_ID.fnb).paint
		expect(paint["circle-color"]).toEqual([
			"match",
			["get", "category"],
			"cafe",
			"v--cat-kafe",
			"restaurant",
			"v--cat-resto",
			"v--cat-kudapan",
		])
		expect(paint["circle-stroke-color"]).toEqual([
			"match",
			["get", "category"],
			"cafe",
			"v--cat-kafe-line",
			"restaurant",
			"v--cat-resto-line",
			"v--cat-kudapan-line",
		])
		expect(paint["circle-radius"]).toEqual([
			"interpolate",
			["linear"],
			["zoom"],
			11,
			1.6,
			13,
			2.6,
			15,
			4,
			17,
			6,
		])
		expect(layerOf(map, LAYER_ID.pullers).paint["circle-stroke-color"]).toBe("v--gen-ring")
	})

	it("memasang label kecamatan mulai zoom 12.2", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context())
		expect(layerOf(map, LAYER_ID.label).minzoom).toBe(12.2)
	})

	it("melewati label bila gaya tidak punya glyphs", () => {
		const map = new FakeMap({})
		map.glyphs = undefined
		addAreaLayers(map as unknown as MapLibreMap, context())
		expect(map.layers.has(LAYER_ID.label)).toBe(false)
		expect(map.sources.has(SOURCE_ID.labels)).toBe(false)
		expect(map.layers.size).toBe(7)
	})

	it("hanya menambah sekali bila sumber sudah ada", () => {
		const map = new FakeMap({})
		addAreaLayers(map as unknown as MapLibreMap, context())
		const calls = map.addLayer.mock.calls.length
		expect(addAreaLayers(map as unknown as MapLibreMap, context())).toBe(false)
		expect(map.addLayer.mock.calls.length).toBe(calls)
	})
})

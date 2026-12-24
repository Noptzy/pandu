import type { Map as MapLibreMap } from "maplibre-gl"
import { beforeEach, describe, expect, it } from "vitest"
import { areaIdFilter, fillColor, fnbFilter, LAYER_ID, pullerFilter } from "../map-layers.ts"
import { readMapTokens } from "../map-styles.ts"
import { DEFAULT_LAYERS } from "../map-types.ts"
import {
	applyHover,
	applyLayerFilters,
	applyMarks,
	applyMode,
	applySelection,
} from "../map-updates.ts"
import { FakeMap, resetFakes } from "./fake-maplibre.ts"

function mapWith(...ids: string[]) {
	const map = new FakeMap({})
	for (const id of ids) map.layers.set(id, {})
	return { map, typed: map as unknown as MapLibreMap }
}

beforeEach(resetFakes)

describe("applyHover", () => {
	it("menyorot area yang ditunjuk dan mengosongkan bila null", () => {
		const { map, typed } = mapWith(LAYER_ID.hover)
		applyHover(typed, 3)
		applyHover(typed, null)
		expect(map.setFilter).toHaveBeenNthCalledWith(1, LAYER_ID.hover, areaIdFilter([3]))
		expect(map.setFilter).toHaveBeenNthCalledWith(2, LAYER_ID.hover, areaIdFilter([]))
	})

	it("tidak melakukan apa pun sebelum lapisan ada", () => {
		const { map, typed } = mapWith()
		applyHover(typed, 3)
		expect(map.setFilter).not.toHaveBeenCalled()
	})
})

describe("applySelection", () => {
	it("mengatur garis pilihan dan lapisan selubungnya", () => {
		const { map, typed } = mapWith(LAYER_ID.select, LAYER_ID.selectCase)
		applySelection(typed, 7)
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.select, areaIdFilter([7]))
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.selectCase, areaIdFilter([7]))
	})

	it("mengosongkan pilihan dan melewati bila lapisan belum ada", () => {
		const loaded = mapWith(LAYER_ID.select, LAYER_ID.selectCase)
		applySelection(loaded.typed, null)
		expect(loaded.map.setFilter).toHaveBeenCalledWith(LAYER_ID.select, areaIdFilter([]))
		const empty = mapWith()
		applySelection(empty.typed, 7)
		expect(empty.map.setFilter).not.toHaveBeenCalled()
	})
})

describe("applyMarks", () => {
	it("mengatur kerangka putus-putus area yang dibandingkan", () => {
		const { map, typed } = mapWith(LAYER_ID.mark)
		applyMarks(typed, [1, 2])
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.mark, areaIdFilter([1, 2]))
	})

	it("melewati bila lapisan belum ada", () => {
		const { map, typed } = mapWith()
		applyMarks(typed, [1])
		expect(map.setFilter).not.toHaveBeenCalled()
	})
})

describe("applyLayerFilters", () => {
	it("memperbarui filter titik F&B dan penarik", () => {
		const { map, typed } = mapWith(LAYER_ID.fnb, LAYER_ID.pullers)
		const layers = { ...DEFAULT_LAYERS, mal: true }
		applyLayerFilters(typed, layers)
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.fnb, fnbFilter(layers))
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.pullers, pullerFilter(layers))
	})

	it("melewati bila lapisan belum ada", () => {
		const { map, typed } = mapWith()
		applyLayerFilters(typed, DEFAULT_LAYERS)
		expect(map.setFilter).not.toHaveBeenCalled()
	})
})

describe("applyMode", () => {
	it("mengganti warna isian sesuai mode", () => {
		const { map, typed } = mapWith(LAYER_ID.fill)
		const tokens = readMapTokens((name) => name)
		applyMode(typed, "sebaran", tokens)
		expect(map.setPaintProperty).toHaveBeenCalledWith(
			LAYER_ID.fill,
			"fill-color",
			fillColor("sebaran", tokens),
		)
	})

	it("melewati bila lapisan belum ada", () => {
		const { map, typed } = mapWith()
		applyMode(
			typed,
			"kopi",
			readMapTokens((name) => name),
		)
		expect(map.setPaintProperty).not.toHaveBeenCalled()
	})
})

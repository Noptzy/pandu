import { DEFAULT_LAYERS } from "@web/components/features/map"
import { beforeEach, describe, expect, it } from "vitest"
import { layerActions, layersStore, selectLayers } from "../layers-store.ts"

beforeEach(() => layerActions.reset())

describe("layersStore", () => {
	it("mulai dari bawaan peta: titik usaha menyala, penarik keramaian mati", () => {
		expect(selectLayers(layersStore.get())).toEqual(DEFAULT_LAYERS)
		expect(layersStore.get()).toMatchObject({ kafe: true, kampus: false })
	})

	it("mengubah satu lapisan tanpa menyentuh yang lain dan memberi objek baru", () => {
		const before = layersStore.get()
		layerActions.set("kampus", true)
		expect(layersStore.get()).not.toBe(before)
		expect(layersStore.get()).toEqual({ ...DEFAULT_LAYERS, kampus: true })
	})

	it("mematikan lalu menyalakan kembali", () => {
		layerActions.set("kafe", false)
		expect(layersStore.get().kafe).toBe(false)
		layerActions.set("kafe", true)
		expect(layersStore.get().kafe).toBe(true)
	})

	it("kembali ke bawaan saat direset dan tidak merusak konstanta bawaan", () => {
		layerActions.set("mal", true)
		layerActions.reset()
		expect(layersStore.get()).toEqual(DEFAULT_LAYERS)
		expect(DEFAULT_LAYERS.mal).toBe(false)
	})
})

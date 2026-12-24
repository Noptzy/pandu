import { beforeEach, describe, expect, it } from "vitest"
import { layerActions, layersStore } from "../layers-store.ts"
import { mapActions, mapStore } from "../map-store.ts"
import { enterPeta } from "../peta-session.ts"

beforeEach(() => {
	mapActions.reset()
	layerActions.reset()
})

describe("enterPeta", () => {
	it("mengosongkan sisa pencarian, perbandingan, dan laci dari kunjungan sebelumnya", () => {
		mapActions.setSearchText("sisa")
		mapActions.toggleCompare(1)
		mapActions.setMethodOpen(true)
		mapActions.rememberProfile("makan")
		enterPeta()
		expect(mapStore.get()).toMatchObject({
			searchText: "",
			compareIds: [],
			methodOpen: false,
			rememberedProfile: "kopi",
		})
	})

	it("mengembalikan lapisan peta ke bawaan", () => {
		layerActions.set("kafe", false)
		layerActions.set("mal", true)
		enterPeta()
		expect(layersStore.get()).toMatchObject({ kafe: true, mal: false })
	})

	it("aman dipanggil berulang", () => {
		enterPeta()
		expect(() => enterPeta()).not.toThrow()
	})
})

import { MAX_COMPARE } from "@web/components/features/area/compare-limits.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { mapActions, mapSelectors, mapStore } from "../map-store.ts"

beforeEach(() => mapActions.reset())

describe("mapStore awal", () => {
	it("mulai tanpa pencarian, perbandingan, atau laci terbuka", () => {
		expect(mapStore.get()).toEqual({
			rememberedProfile: "kopi",
			hoverAreaId: null,
			quietAreaId: null,
			searchText: "",
			compareIds: [],
			panelView: "detail",
			listExpanded: false,
			tab: "jelajah",
			methodOpen: false,
			mapFallback: false,
			mapFailed: false,
		})
	})

	it("tidak menyimpan salinan mode atau kecamatan terpilih, karena itu milik alamat", () => {
		expect(Object.keys(mapStore.get())).not.toEqual(
			expect.arrayContaining(["mode", "selectedAreaId", "mapPickId", "leftTab", "profile"]),
		)
	})
})

describe("rememberProfile", () => {
	it("mengingat profil terakhir untuk mode kepadatan", () => {
		mapActions.rememberProfile("makan")
		expect(mapStore.get().rememberedProfile).toBe("makan")
	})

	it("tidak membuat state baru bila profilnya sama", () => {
		mapActions.rememberProfile("makan")
		const before = mapStore.get()
		mapActions.rememberProfile("makan")
		expect(mapStore.get()).toBe(before)
	})

	it("kembali ke kopi saat direset", () => {
		mapActions.rememberProfile("makan")
		mapActions.reset()
		expect(mapStore.get().rememberedProfile).toBe("kopi")
	})
})

describe("hover", () => {
	it("menyimpan dan melepas hover", () => {
		mapActions.setHover(4)
		expect(mapStore.get().hoverAreaId).toBe(4)
		mapActions.setHover(null)
		expect(mapStore.get().hoverAreaId).toBeNull()
	})

	it("hanya melepas hover milik kecamatan yang sama", () => {
		mapActions.setHover(7)
		mapActions.releaseHover(3)
		expect(mapStore.get().hoverAreaId).toBe(7)
		mapActions.releaseHover(7)
		expect(mapStore.get().hoverAreaId).toBeNull()
	})

	it("tidak membuat state baru untuk hover yang sama", () => {
		mapActions.setHover(2)
		const before = mapStore.get()
		mapActions.setHover(2)
		expect(mapStore.get()).toBe(before)
	})
})

describe("toggleCompare", () => {
	it("menambah sampai tiga area lalu menolak yang keempat", () => {
		expect([1, 2, 3].map((id) => mapActions.toggleCompare(id))).toEqual(["added", "added", "added"])
		expect(mapActions.toggleCompare(4)).toBe("full")
		expect(mapStore.get().compareIds).toEqual([1, 2, 3])
		expect(MAX_COMPARE).toBe(3)
	})

	it("mengeluarkan area yang sudah ada walau daftar penuh", () => {
		for (const id of [1, 2, 3]) mapActions.toggleCompare(id)
		expect(mapActions.toggleCompare(2)).toBe("removed")
		expect(mapStore.get().compareIds).toEqual([1, 3])
	})

	it("menyimpan nomor 0 sebagai pilihan sah", () => {
		expect(mapActions.toggleCompare(0)).toBe("added")
		expect(mapStore.get().compareIds).toEqual([0])
	})

	it("kembali ke rincian saat tersisa kurang dari dua area", () => {
		mapActions.toggleCompare(1)
		mapActions.toggleCompare(2)
		mapActions.showCompare()
		expect(mapStore.get().panelView).toBe("compare")
		mapActions.toggleCompare(2)
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("tetap di perbandingan selama masih ada dua area", () => {
		for (const id of [1, 2, 3]) mapActions.toggleCompare(id)
		mapActions.showCompare()
		mapActions.toggleCompare(3)
		expect(mapStore.get().panelView).toBe("compare")
	})

	it("menolak membuka perbandingan dengan satu area", () => {
		mapActions.toggleCompare(1)
		mapActions.showCompare()
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("showDetail tidak mengubah state bila sudah di rincian", () => {
		const before = mapStore.get()
		mapActions.showDetail()
		expect(mapStore.get()).toBe(before)
	})

	it("mengosongkan pilihan dan menutup perbandingan", () => {
		mapActions.toggleCompare(1)
		mapActions.toggleCompare(2)
		mapActions.showCompare()
		mapActions.clearCompare()
		expect(mapStore.get()).toMatchObject({ compareIds: [], panelView: "detail" })
	})
})

describe("keadaan antarmuka", () => {
	it("menyimpan teks pencarian apa adanya", () => {
		mapActions.setSearchText("  Cobl 100% _ ")
		expect(mapStore.get().searchText).toBe("  Cobl 100% _ ")
	})

	it("membuka dan menutup laci, daftar, dan catatan peta cadangan", () => {
		mapActions.setMethodOpen(true)
		mapActions.toggleList()
		mapActions.setMapFallback(true)
		mapActions.setMapFailed(true)
		expect(mapStore.get()).toMatchObject({
			methodOpen: true,
			listExpanded: true,
			mapFallback: true,
			mapFailed: true,
		})
		mapActions.toggleList()
		expect(mapStore.get().listExpanded).toBe(false)
	})

	it("reset mengembalikan semuanya", () => {
		mapActions.rememberProfile("makan")
		mapActions.toggleCompare(2)
		mapActions.setMapFailed(true)
		mapActions.reset()
		expect(mapStore.get().compareIds).toEqual([])
		expect(mapStore.get().rememberedProfile).toBe("kopi")
		expect(mapStore.get().mapFailed).toBe(false)
	})
})

describe("kecamatan bawaan", () => {
	it("diingat sekali, termasuk nomor 0, dan hilang saat halaman dimasuki lagi", () => {
		mapActions.setQuietArea(0)
		expect(mapStore.get().quietAreaId).toBe(0)
		mapActions.reset()
		expect(mapStore.get().quietAreaId).toBeNull()
	})
})

describe("mapSelectors", () => {
	it("membaca tiap bagian state", () => {
		mapActions.rememberProfile("makan")
		mapActions.setSearchText("x")
		mapActions.setHover(1)
		mapActions.setMapFailed(true)
		const state = mapStore.get()
		expect(mapSelectors.rememberedProfile(state)).toBe("makan")
		expect(mapSelectors.searchText(state)).toBe("x")
		expect(mapSelectors.hoverAreaId(state)).toBe(1)
		expect(mapSelectors.compareIds(state)).toEqual([])
		expect(mapSelectors.panelView(state)).toBe("detail")
		expect(mapSelectors.listExpanded(state)).toBe(false)
		expect(mapSelectors.methodOpen(state)).toBe(false)
		expect(mapSelectors.mapFallback(state)).toBe(false)
		expect(mapSelectors.mapFailed(state)).toBe(true)
	})
})

describe("pembanding dari asisten", () => {
	it("mengganti pembanding tanpa ganda dan tidak melebihi tiga", () => {
		mapActions.toggleCompare(9)
		mapActions.setCompare([1, 1, 2, 3, 4])
		expect(mapStore.get().compareIds).toEqual([1, 2, 3])
	})
})

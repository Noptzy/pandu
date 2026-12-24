import { describe, expect, it, vi } from "vitest"
import { areaIdFilter, LAYER_ID } from "../map-layers.ts"
import { HOME_BOUNDS } from "../map-styles.ts"
import { corners, loaded, registerControllerLifecycle, start } from "./controller-harness.ts"
import { FakeMarker } from "./fake-maplibre.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

registerControllerLifecycle()

describe("select", () => {
	it("terbang ke area dengan padding dan batas zoom", () => {
		const { controller, map } = loaded()
		const padding = { top: 10, bottom: 20, left: 30, right: 40 }
		controller.select(3, { fly: true, padding })
		expect(map.fitBounds).toHaveBeenCalledWith(corners(3), { padding, maxZoom: 14, duration: 800 })
	})

	it("memakai padding 60 bila tidak diberikan", () => {
		const { controller, map } = loaded()
		controller.select(3, { fly: true })
		expect(map.fitBounds).toHaveBeenCalledWith(corners(3), {
			padding: 60,
			maxZoom: 14,
			duration: 800,
		})
	})

	it("hanya menyorot garis pilihan tanpa terbang bila fly tidak diminta", () => {
		const { controller, map } = loaded()
		controller.select(3)
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.select, areaIdFilter([3]))
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.selectCase, areaIdFilter([3]))
		expect(map.fitBounds).not.toHaveBeenCalled()
	})

	it("mengosongkan pilihan dan tidak terbang untuk null", () => {
		const { controller, map } = loaded()
		controller.select(null, { fly: true })
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.select, areaIdFilter([]))
		expect(map.fitBounds).not.toHaveBeenCalled()
	})

	it("tidak terbang ke area yang tidak dikenal", () => {
		const { controller, map } = loaded()
		controller.select(999, { fly: true })
		expect(map.fitBounds).not.toHaveBeenCalled()
	})
})

describe("letters", () => {
	it("menggambar huruf, mengatur kerangka putus-putus, dan menyesuaikan batas", () => {
		const { controller, map } = loaded()
		controller.letters([1, 4], 80)
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.mark, areaIdFilter([1, 4]))
		const texts = FakeMarker.instances.slice(-5).map((marker) => marker.element.textContent)
		expect(texts).toEqual(["1", "3", "4", "A", "B"])
		expect(map.fitBounds).toHaveBeenCalledWith(
			[
				[corners(1)[0]?.[0], corners(1)[0]?.[1]],
				[corners(4)[1]?.[0], corners(4)[1]?.[1]],
			],
			{ padding: 80, maxZoom: 13.5, duration: 900 },
		)
	})

	it("membatasi huruf pada tiga area", () => {
		const { controller } = loaded()
		controller.letters([0, 1, 2, 3])
		const letters = FakeMarker.instances.filter((marker) =>
			marker.element.className.includes("letter"),
		)
		expect(letters.map((marker) => marker.element.textContent)).toEqual(["A", "B", "C"])
	})

	it("tidak menyesuaikan batas tanpa padding atau tanpa area", () => {
		const { controller, map } = loaded()
		controller.letters([1, 2])
		controller.letters([], 50)
		controller.letters([999], 50)
		expect(map.fitBounds).not.toHaveBeenCalled()
	})

	it("mengembalikan penanda angka saat huruf dikosongkan", () => {
		const { controller } = loaded()
		controller.letters([0, 1])
		controller.letters([])
		const latest = FakeMarker.instances.slice(-5).map((marker) => marker.element.textContent)
		expect(latest).toEqual(["1", "2", "3", "4", "5"])
	})
})

describe("home dan resize", () => {
	it("kembali ke batas Bandung dengan padding bawaan atau pilihan", () => {
		const { controller, map } = loaded()
		controller.home()
		controller.home({ top: 30, bottom: 30, left: 330, right: 420 })
		expect(map.fitBounds).toHaveBeenNthCalledWith(1, HOME_BOUNDS, { padding: 40, duration: 800 })
		expect(map.fitBounds).toHaveBeenNthCalledWith(2, HOME_BOUNDS, {
			padding: { top: 30, bottom: 30, left: 330, right: 420 },
			duration: 800,
		})
	})

	it("meneruskan resize ke peta", () => {
		const { controller, map } = loaded()
		controller.resize()
		expect(map.resize).toHaveBeenCalledTimes(1)
	})

	it("mengekspos instance peta", () => {
		const { controller, map } = start()
		expect(controller.map).toBe(map)
	})
})

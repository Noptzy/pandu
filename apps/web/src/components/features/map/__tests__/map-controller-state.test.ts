import { describe, expect, it, vi } from "vitest"
import { fillColor, fnbFilter, LAYER_ID } from "../map-layers.ts"
import { SOURCE_ID } from "../map-sources.ts"
import { readMapTokens } from "../map-styles.ts"
import { loaded, registerControllerLifecycle, start } from "./controller-harness.ts"
import { FakeMarker } from "./fake-maplibre.ts"
import { areas, fnb, metrics, pullers } from "./map-fixtures.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

registerControllerLifecycle()

describe("mode", () => {
	it("mengganti warna isian dan penanda peringkat", () => {
		const { controller, map } = loaded()
		controller.mode("makan")
		expect(map.setPaintProperty).toHaveBeenCalledWith(
			LAYER_ID.fill,
			"fill-color",
			fillColor("makan", readMapTokens()),
		)
		const latest = FakeMarker.instances
			.slice(-5)
			.map((marker) => marker.element.getAttribute("aria-label"))
		expect(latest[0]).toBe("Area 6, peringkat 1")
	})

	it("tidak berbuat apa pun bila mode sama", () => {
		const { controller, map } = loaded()
		const before = FakeMarker.instances.length
		controller.mode("kopi")
		expect(map.setPaintProperty).not.toHaveBeenCalled()
		expect(FakeMarker.instances.length).toBe(before)
	})

	it("menyimpan mode untuk gaya yang belum termuat", () => {
		const { controller, map } = start()
		controller.mode("sebaran")
		expect(map.setPaintProperty).not.toHaveBeenCalled()
		map.loadStyle()
		const paint = (map.layers.get(LAYER_ID.fill) as { paint: Record<string, unknown> }).paint
		expect(paint["fill-color"]).toEqual(fillColor("sebaran", readMapTokens()))
	})
})

describe("selected", () => {
	it("melaporkan kecamatan yang sedang dipilih", () => {
		const { controller } = loaded()
		expect(controller.selected()).toBeNull()
		controller.select(3)
		expect(controller.selected()).toBe(3)
		controller.select(null)
		expect(controller.selected()).toBeNull()
	})

	it("tetap mencatat pilihan sebelum gaya peta termuat", () => {
		const { controller } = start()
		controller.select(2)
		expect(controller.selected()).toBe(2)
	})
})

describe("layers", () => {
	it("memperbarui filter titik F&B dan penarik", () => {
		const { controller, map } = loaded()
		controller.layers({ resto: false, sekolah: true })
		const filters = map.setFilter.mock.calls.map(([id]) => id)
		expect(filters).toEqual([LAYER_ID.fnb, LAYER_ID.pullers])
	})

	it("hanya mengubah lapisan yang disebut dan mempertahankan sisanya", () => {
		const { controller, map } = loaded()
		controller.layers({ resto: false })
		controller.layers({ sekolah: true })
		const [, filter] = map.setFilter.mock.calls.filter(([id]) => id === LAYER_ID.fnb).at(-1) ?? []
		expect(filter).toEqual(
			fnbFilter({
				kafe: true,
				resto: false,
				kudapan: true,
				kampus: false,
				kantor: false,
				mal: false,
				sekolah: true,
			}),
		)
	})

	it("tidak menyentuh filter sebelum gaya termuat", () => {
		const { controller, map } = start()
		controller.layers({ kafe: false })
		expect(map.setFilter).not.toHaveBeenCalled()
	})
})

describe("setData", () => {
	it("tidak melakukan apa pun bila data sama", () => {
		const { controller, map } = loaded()
		const before = FakeMarker.instances.length
		controller.setData({ areas, metrics, fnb, pullers })
		expect(FakeMarker.instances.length).toBe(before)
		expect(map.sources.get(SOURCE_ID.areas)?.setData).not.toHaveBeenCalled()
	})

	it("memperbarui sumber dan penanda bila data berubah", () => {
		const { controller, map } = loaded()
		const next = {
			...metrics,
			kopi: { ...metrics.kopi, 0: { level: 0 as const, value: 1, rank: 7 } },
		}
		controller.setData({ areas, metrics: next, fnb, pullers })
		expect(map.sources.get(SOURCE_ID.areas)?.setData).toHaveBeenCalledTimes(1)
		expect(map.sources.get(SOURCE_ID.fnb)?.setData).toHaveBeenCalledTimes(1)
		const latest = FakeMarker.instances.slice(-5).map((marker) => marker.element.textContent)
		expect(latest).toEqual(["1", "2", "3", "4", "5"])
		expect(FakeMarker.instances.at(-5)?.element.getAttribute("aria-label")).toBe(
			"Area 1, peringkat 1",
		)
	})

	it("menerima data kosong tanpa gagal", () => {
		const { controller } = loaded()
		const empty = { type: "FeatureCollection" as const, features: [] }
		expect(() =>
			controller.setData({
				areas: empty,
				metrics: { kopi: {}, makan: {}, sebaran: {} },
				fnb: empty,
				pullers: empty,
			}),
		).not.toThrow()
	})
})

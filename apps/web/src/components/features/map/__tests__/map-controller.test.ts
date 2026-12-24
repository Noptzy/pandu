import { describe, expect, it, vi } from "vitest"
import { areaIdFilter, fillColor, fnbFilter, LAYER_ID } from "../map-layers.ts"
import { readMapTokens, STYLE_URLS } from "../map-styles.ts"
import { loaded, registerControllerLifecycle, root, start } from "./controller-harness.ts"
import { FakeMarker, FakePopup } from "./fake-maplibre.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

registerControllerLifecycle()

describe("pembuatan peta", () => {
	it("memakai gaya terang, pusat Bandung, zoom bawaan, dan atribusi", () => {
		const { map } = start()
		expect(map.options).toMatchObject({
			style: STYLE_URLS.light,
			center: [107.632, -6.92],
			zoom: 11.6,
			minZoom: 10.4,
			maxZoom: 18,
			attributionControl: {
				compact: true,
				customAttribution: "© kontributor OpenStreetMap, Overture Maps, OpenFreeMap",
			},
		})
	})

	it("memakai gaya gelap bila html sudah gelap", () => {
		root.classList.add("dark")
		expect(start().map.options.style).toBe(STYLE_URLS.dark)
	})

	it("menerima zoom dan posisi kontrol dari opsi", () => {
		const { map } = start({ zoom: 11.4, controls: "bottom-left" })
		expect(map.options.zoom).toBe(11.4)
		expect(map.addControl).toHaveBeenCalledWith(expect.anything(), "bottom-left")
	})

	it("memasang kontrol zoom di kanan bawah tanpa kompas secara bawaan", () => {
		const { map } = start()
		const [control, position] = map.addControl.mock.calls[0] ?? []
		expect(position).toBe("bottom-right")
		expect(control.options).toEqual({ showCompass: false })
	})

	it("langsung menggambar penanda peringkat 1 sampai 5", () => {
		start()
		expect(FakeMarker.instances.map((marker) => marker.element.textContent)).toEqual([
			"1",
			"2",
			"3",
			"4",
			"5",
		])
	})
})

describe("style.load", () => {
	it("menambah sumber dan lapisan sekali saja", () => {
		const { map } = start()
		map.loadStyle()
		map.loadStyle()
		expect(map.addSource).toHaveBeenCalledTimes(4)
		expect(map.addLayer).toHaveBeenCalledTimes(8)
	})

	it("mewarnai poligon dengan token skor yang dibaca dari dokumen", () => {
		root.style.setProperty("--score-3", "#123456")
		const { map } = loaded()
		root.style.removeProperty("--score-3")
		const paint = (map.layers.get(LAYER_ID.fill) as { paint: Record<string, unknown> }).paint
		expect(paint["fill-color"]).toEqual(
			fillColor(
				"kopi",
				readMapTokens((name) => (name === "--score-3" ? "#123456" : "")),
			),
		)
	})

	it("membatalkan gaya cadangan setelah gaya termuat", () => {
		const onFallback = vi.fn()
		const { map } = start({ onFallback })
		map.loadStyle()
		vi.advanceTimersByTime(20000)
		expect(map.setStyle).not.toHaveBeenCalled()
		expect(onFallback).not.toHaveBeenCalled()
	})

	it("menerapkan pilihan, huruf, dan lapisan yang diatur sebelum gaya termuat", () => {
		const { controller, map } = start()
		controller.select(2)
		controller.letters([1, 3])
		controller.layers({ kafe: false })
		map.loadStyle()
		expect((map.layers.get(LAYER_ID.select) as { filter: unknown }).filter).toEqual(
			areaIdFilter([2]),
		)
		expect((map.layers.get(LAYER_ID.mark) as { filter: unknown }).filter).toEqual(
			areaIdFilter([1, 3]),
		)
		expect((map.layers.get(LAYER_ID.fnb) as { filter: unknown }).filter).toEqual(
			fnbFilter({
				kafe: false,
				resto: true,
				kudapan: true,
				kampus: false,
				kantor: false,
				mal: false,
				sekolah: false,
			}),
		)
	})
})

describe("hover", () => {
	it("menyorot area dari daftar tanpa memanggil onHover", () => {
		const onHover = vi.fn()
		const { controller, map } = loaded({ onHover })
		controller.hover(4)
		expect(map.setFilter).toHaveBeenCalledWith(LAYER_ID.hover, areaIdFilter([4]))
		expect(onHover).not.toHaveBeenCalled()
	})

	it("memberi tahu onHover saat kursor menyorot dan meninggalkan area", () => {
		const onHover = vi.fn()
		const { map } = loaded({ onHover })
		const event = { features: [{ properties: { id: 2 } }], point: {}, lngLat: {} }
		map.emit(`mousemove:${LAYER_ID.fill}`, event)
		map.emit(`mousemove:${LAYER_ID.fill}`, event)
		map.emit(`mouseleave:${LAYER_ID.fill}`)
		expect(onHover.mock.calls).toEqual([[2], [null]])
	})

	it("memakai nama dan nilai area pada tooltip", () => {
		const { map } = loaded()
		map.emit(`mousemove:${LAYER_ID.fill}`, {
			features: [{ properties: { id: 1 } }],
			point: {},
			lngLat: {},
		})
		expect(FakePopup.instances[0]?.html).toBe(
			'<div class="pk-tip"><b>Area 1</b><span>Skor 88 · peringkat 2</span></div>',
		)
	})
})

describe("klik", () => {
	it("memanggil onSelect saat poligon diklik", () => {
		const onSelect = vi.fn()
		const { map } = loaded({ onSelect })
		map.emit(`click:${LAYER_ID.fill}`, { features: [{ properties: { id: 5 } }] })
		expect(onSelect).toHaveBeenCalledWith(5)
	})

	it("memanggil onSelect saat penanda peringkat diklik", () => {
		const onSelect = vi.fn()
		start({ onSelect })
		FakeMarker.instances[2]?.element.click()
		expect(onSelect).toHaveBeenCalledWith(2)
	})

	it("tidak gagal tanpa onSelect", () => {
		const { map } = loaded()
		expect(() =>
			map.emit(`click:${LAYER_ID.fill}`, { features: [{ properties: { id: 5 } }] }),
		).not.toThrow()
	})
})

describe("destroy", () => {
	it("membersihkan penanda, tooltip, dan peta", () => {
		const { controller, map } = loaded()
		controller.destroy()
		expect(map.remove).toHaveBeenCalledTimes(1)
		expect(FakePopup.instances[0]?.remove).toHaveBeenCalled()
		for (const marker of FakeMarker.instances) expect(marker.remove).toHaveBeenCalled()
	})

	it("membatalkan penghitung waktu gaya cadangan", () => {
		const onFallback = vi.fn()
		const { controller, map } = start({ onFallback })
		controller.destroy()
		vi.advanceTimersByTime(10000)
		expect(map.setStyle).not.toHaveBeenCalled()
		expect(onFallback).not.toHaveBeenCalled()
	})
})

import type { Map as MapLibreMap, Popup } from "maplibre-gl"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { type AreaEventBindings, bindAreaEvents } from "../map-events.ts"
import { LAYER_ID } from "../map-layers.ts"
import { FakeMap, FakePopup, resetFakes } from "./fake-maplibre.ts"

const FILL_MOVE = `mousemove:${LAYER_ID.fill}`
const FILL_LEAVE = `mouseleave:${LAYER_ID.fill}`
const FILL_CLICK = `click:${LAYER_ID.fill}`
const FNB_MOVE = `mousemove:${LAYER_ID.fnb}`

function areaEvent(id: unknown) {
	return {
		features: [{ properties: { id } }],
		point: { x: 4, y: 5 },
		lngLat: { lng: 107, lat: -6 },
	}
}

function setup(hoveredId: number | null = null) {
	resetFakes()
	const map = new FakeMap({})
	const popup = new FakePopup({})
	const bindings = {
		hovered: vi.fn(() => hoveredId),
		hover: vi.fn(),
		select: vi.fn(),
		areaTip: vi.fn((id: number) => `<b>Area ${id}</b>`),
	} satisfies AreaEventBindings
	bindAreaEvents(map as unknown as MapLibreMap, popup as unknown as Popup, bindings)
	return { map, popup, bindings }
}

beforeEach(resetFakes)

describe("mousemove di atas area", () => {
	it("menyorot area, mengubah kursor, dan menampilkan tooltip", () => {
		const { map, popup, bindings } = setup()
		map.emit(FILL_MOVE, areaEvent(3))
		expect(bindings.hover).toHaveBeenCalledWith(3)
		expect(map.canvas.style.cursor).toBe("pointer")
		expect(map.queryRenderedFeatures).toHaveBeenCalledWith(
			{ x: 4, y: 5 },
			{ layers: [LAYER_ID.fnb] },
		)
		expect(popup.setLngLat).toHaveBeenCalledWith({ lng: 107, lat: -6 })
		expect(popup.html).toBe("<b>Area 3</b>")
		expect(popup.addTo).toHaveBeenCalledWith(map)
	})

	it("tidak menyorot ulang area yang sudah disorot", () => {
		const { map, bindings } = setup(3)
		map.emit(FILL_MOVE, areaEvent(3))
		expect(bindings.hover).not.toHaveBeenCalled()
	})

	it("menyembunyikan tooltip area saat kursor berada di atas titik F&B", () => {
		const { map, popup } = setup()
		map.queryRenderedFeatures.mockReturnValue([{}])
		map.emit(FILL_MOVE, areaEvent(3))
		expect(popup.addTo).not.toHaveBeenCalled()
	})

	it("mengabaikan kejadian tanpa fitur atau dengan id bukan angka", () => {
		const { map, bindings, popup } = setup()
		map.emit(FILL_MOVE, { features: [], point: {}, lngLat: {} })
		map.emit(FILL_MOVE, { point: {}, lngLat: {} })
		map.emit(FILL_MOVE, areaEvent("3"))
		expect(bindings.hover).not.toHaveBeenCalled()
		expect(popup.addTo).not.toHaveBeenCalled()
	})
})

describe("mouseleave dari area", () => {
	it("menghapus sorotan, kursor, dan tooltip", () => {
		const { map, popup, bindings } = setup()
		map.canvas.style.cursor = "pointer"
		map.emit(FILL_LEAVE)
		expect(bindings.hover).toHaveBeenCalledWith(null)
		expect(map.canvas.style.cursor).toBe("")
		expect(popup.remove).toHaveBeenCalled()
	})
})

describe("klik pada area", () => {
	it("memilih area yang diklik", () => {
		const { map, bindings } = setup()
		map.emit(FILL_CLICK, areaEvent(8))
		expect(bindings.select).toHaveBeenCalledWith(8)
	})

	it("mengabaikan klik tanpa fitur", () => {
		const { map, bindings } = setup()
		map.emit(FILL_CLICK, { features: undefined })
		expect(bindings.select).not.toHaveBeenCalled()
	})
})

describe("mousemove di atas titik F&B", () => {
	function pointEvent(properties: Record<string, unknown> | undefined) {
		return { features: properties ? [{ properties }] : [], lngLat: { lng: 1, lat: 2 } }
	}

	it("menampilkan nama dan jenis usaha", () => {
		const { map, popup } = setup()
		map.emit(FNB_MOVE, pointEvent({ name: "Kopi Satu", category: "cafe" }))
		expect(popup.html).toBe('<div class="pk-tip"><b>Kopi Satu</b><span>Kafe</span></div>')
		expect(popup.addTo).toHaveBeenCalledWith(map)
	})

	it("memakai Tanpa nama bila titik tidak punya nama", () => {
		const { map, popup } = setup()
		map.emit(FNB_MOVE, pointEvent({ category: "snack" }))
		expect(popup.html).toContain("<b>Tanpa nama</b>")
	})

	it("tidak menampilkan apa pun bila tidak ada fitur", () => {
		const { map, popup } = setup()
		map.emit(FNB_MOVE, pointEvent(undefined))
		expect(popup.addTo).not.toHaveBeenCalled()
	})
})

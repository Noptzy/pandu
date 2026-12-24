import type { Map as MapLibreMap } from "maplibre-gl"
import { afterEach, describe, expect, it, vi } from "vitest"
import { cameraFor, keepPageScroll } from "../map-embed.ts"
import { HOME_BOUNDS } from "../map-styles.ts"

afterEach(() => vi.unstubAllGlobals())

describe("cameraFor", () => {
	it("memakai tampilan biasa di halaman Peta", () => {
		expect(cameraFor({ zoom: 12 }, new Map())).toMatchObject({ zoom: 12, minZoom: 10.4 })
	})

	it("menampilkan seluruh kota bila kecamatannya tidak ada", () => {
		expect(cameraFor({ embeddedOn: [] }, new Map()).bounds).toBe(HOME_BOUNDS)
		expect(cameraFor({ embeddedOn: [99] }, new Map()).bounds).toBe(HOME_BOUNDS)
	})
})

function fakeMap(container: HTMLElement) {
	return {
		scrollZoom: { disable: vi.fn() },
		dragPan: { disable: vi.fn() },
		getContainer: () => container,
		once: (_type: string, run: () => void) => run(),
	}
}

describe("keepPageScroll", () => {
	it("tidak merebut gulir halaman dan melipat atribusi", () => {
		const container = document.createElement("div")
		container.innerHTML =
			'<details open class="maplibregl-ctrl-attrib maplibregl-compact-show"></details>'
		const map = fakeMap(container)
		keepPageScroll(map as unknown as MapLibreMap)
		expect(map.scrollZoom.disable).toHaveBeenCalledOnce()
		expect(map.dragPan.disable).not.toHaveBeenCalled()
		expect(container.firstElementChild).not.toHaveAttribute("open")
		expect(container.firstElementChild).not.toHaveClass("maplibregl-compact-show")
	})

	it("melepas geser satu jari di layar sentuh", () => {
		vi.stubGlobal("matchMedia", () => ({ matches: true }))
		const map = fakeMap(document.createElement("div"))
		keepPageScroll(map as unknown as MapLibreMap)
		expect(map.dragPan.disable).toHaveBeenCalledOnce()
	})
})

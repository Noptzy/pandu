import type { Map as MapLibreMap } from "maplibre-gl"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { indexAreas } from "../map-geometry.ts"
import { drawMarkers, markerSpecs, rankedIds } from "../map-markers.ts"
import { FakeMap, FakeMarker, resetFakes } from "./fake-maplibre.ts"
import { areas, metrics } from "./map-fixtures.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

const spots = indexAreas(areas)

beforeEach(resetFakes)

describe("rankedIds", () => {
	it("mengurutkan menurut peringkat dan memotong sesuai jumlah", () => {
		expect(rankedIds(metrics.makan, 3)).toEqual([6, 5, 4])
		expect(rankedIds(metrics.kopi, 2)).toEqual([0, 1])
	})

	it("menangani masukan kosong dan jumlah nol", () => {
		expect(rankedIds({}, 5)).toEqual([])
		expect(rankedIds(metrics.kopi, 0)).toEqual([])
	})
})

describe("markerSpecs", () => {
	it("memberi nomor 1 sampai 5 pada lima peringkat teratas", () => {
		const specs = markerSpecs("kopi", metrics, [])
		expect(specs.map((spec) => [spec.id, spec.text, spec.kind])).toEqual([
			[0, "1", "rank"],
			[1, "2", "rank"],
			[2, "3", "rank"],
			[3, "4", "rank"],
			[4, "5", "rank"],
		])
	})

	it("mengikuti mode yang dipilih", () => {
		expect(markerSpecs("makan", metrics, []).map((spec) => spec.id)).toEqual([6, 5, 4, 3, 2])
	})

	it("mengganti angka dengan huruf A B C pada area yang dibandingkan", () => {
		const specs = markerSpecs("kopi", metrics, [1, 6, 3])
		expect(
			specs.filter((spec) => spec.kind === "rank").map((spec) => [spec.id, spec.text]),
		).toEqual([
			[0, "1"],
			[2, "3"],
			[4, "5"],
		])
		expect(
			specs.filter((spec) => spec.kind === "letter").map((spec) => [spec.id, spec.text]),
		).toEqual([
			[1, "A"],
			[6, "B"],
			[3, "C"],
		])
	})

	it("tidak membuat penanda bila tidak ada nilai", () => {
		expect(markerSpecs("kopi", { kopi: {}, makan: {}, sebaran: {} }, [])).toEqual([])
	})
})

describe("drawMarkers", () => {
	const typedMap = () => new FakeMap({}) as unknown as MapLibreMap

	it("membuat tombol berkelas pk-ring dengan label yang bisa dibaca pembaca layar", () => {
		const specs = markerSpecs("kopi", metrics, [2])
		const drawn = drawMarkers(typedMap(), [], specs, spots, undefined)
		expect(drawn).toHaveLength(5)
		const first = FakeMarker.instances[0]?.element as HTMLButtonElement
		expect(first.tagName).toBe("BUTTON")
		expect(first.type).toBe("button")
		expect(first.className).toBe("pk-ring rank")
		expect(first.textContent).toBe("1")
		expect(first.getAttribute("aria-label")).toBe("Area 0, peringkat 1")
		const letter = FakeMarker.instances.at(-1)?.element as HTMLButtonElement
		expect(letter.className).toBe("pk-ring letter")
		expect(letter.textContent).toBe("A")
		expect(letter.getAttribute("aria-label")).toBe("Area 2, pilihan A")
	})

	it("menaruh penanda di titik tengah area", () => {
		drawMarkers(typedMap(), [], markerSpecs("kopi", metrics, []), spots, undefined)
		expect(FakeMarker.instances[0]?.lngLat).toEqual(spots.get(0)?.center)
	})

	it("memanggil onSelect tanpa meneruskan klik ke peta", () => {
		const onSelect = vi.fn()
		drawMarkers(typedMap(), [], markerSpecs("kopi", metrics, []), spots, onSelect)
		const element = FakeMarker.instances[1]?.element as HTMLButtonElement
		const click = new MouseEvent("click", { bubbles: true, cancelable: true })
		const stop = vi.spyOn(click, "stopPropagation")
		element.dispatchEvent(click)
		expect(onSelect).toHaveBeenCalledWith(1)
		expect(stop).toHaveBeenCalled()
	})

	it("tidak gagal diklik bila onSelect tidak diberikan", () => {
		drawMarkers(typedMap(), [], markerSpecs("kopi", metrics, []), spots, undefined)
		const element = FakeMarker.instances[0]?.element as HTMLButtonElement
		expect(() => element.click()).not.toThrow()
	})

	it("menghapus penanda lama sebelum menggambar yang baru", () => {
		const map = typedMap()
		const first = drawMarkers(map, [], markerSpecs("kopi", metrics, []), spots, undefined)
		const second = drawMarkers(map, first, markerSpecs("makan", metrics, []), spots, undefined)
		for (const marker of first) expect(marker.remove).toHaveBeenCalledTimes(1)
		expect(second).toHaveLength(5)
	})

	it("melewati penanda untuk area yang tidak dikenal dan menerima daftar kosong", () => {
		const unknown = [{ id: 99, text: "1", kind: "rank" as const }]
		expect(drawMarkers(typedMap(), [], unknown, spots, undefined)).toEqual([])
		expect(drawMarkers(typedMap(), [], [], spots, undefined)).toEqual([])
	})
})

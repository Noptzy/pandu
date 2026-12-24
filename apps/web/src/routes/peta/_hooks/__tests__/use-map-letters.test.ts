import { act, renderHook } from "@testing-library/react"
import { FakeMarker, resetFakes } from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { controllerActions } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { makeController } from "@web/test-utils/fake-controller.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMapLetters } from "../use-map-letters.ts"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

beforeEach(() => {
	resetFakes()
	mapActions.reset()
	controllerActions.clear()
})

function setup() {
	const controller = makeController()
	const letters = vi.spyOn(controller, "letters")
	renderHook(() => useMapLetters())
	act(() => controllerActions.set(controller))
	letters.mockClear()
	return letters
}

describe("useMapLetters", () => {
	it("tidak melakukan apa pun sebelum peta siap", () => {
		expect(() => renderHook(() => useMapLetters())).not.toThrow()
	})

	it("memberi huruf pada pilihan perbandingan tanpa menggeser kamera", () => {
		const letters = setup()
		act(() => mapActions.toggleCompare(4))
		expect(letters).toHaveBeenLastCalledWith([4], undefined)
		act(() => mapActions.toggleCompare(9))
		expect(letters).toHaveBeenLastCalledWith([4, 9], undefined)
	})

	it("membingkai semua kecamatan pilihan saat perbandingan dibuka", () => {
		const letters = setup()
		act(() => {
			mapActions.toggleCompare(4)
			mapActions.toggleCompare(9)
		})
		act(() => mapActions.showCompare())
		const [ids, padding] = letters.mock.calls.at(-1) ?? []
		expect(ids).toEqual([4, 9])
		expect(padding).toMatchObject({ top: expect.any(Number), right: expect.any(Number) })
	})

	it("menghapus huruf saat pilihan dikosongkan", () => {
		const letters = setup()
		act(() => {
			mapActions.toggleCompare(4)
			mapActions.toggleCompare(9)
		})
		act(() => mapActions.clearCompare())
		expect(letters).toHaveBeenLastCalledWith([], undefined)
	})

	it("menahan huruf saat dikurangi hingga satu dan perbandingan ditutup", () => {
		const letters = setup()
		act(() => {
			mapActions.toggleCompare(4)
			mapActions.toggleCompare(9)
			mapActions.showCompare()
		})
		act(() => mapActions.toggleCompare(9))
		expect(letters).toHaveBeenLastCalledWith([4], undefined)
	})
})

function letterMarkers() {
	return FakeMarker.instances
		.filter(
			(marker) => marker.element.classList.contains("letter") && !marker.remove.mock.calls.length,
		)
		.map((marker) => [marker.element.textContent, marker.element.getAttribute("aria-label")])
}

describe("useMapLetters dengan peta sungguhan", () => {
	function mount() {
		const controller = makeController()
		renderHook(() => useMapLetters())
		act(() => controllerActions.set(controller))
		return controller
	}

	it("memasang penanda huruf A, B, C di peta menurut urutan pilihan", () => {
		mount()
		act(() => {
			mapActions.toggleCompare(5)
			mapActions.toggleCompare(2)
			mapActions.toggleCompare(0)
		})
		expect(letterMarkers()).toEqual([
			["A", "Area 5, pilihan A"],
			["B", "Area 2, pilihan B"],
			["C", "Area 0, pilihan C"],
		])
	})

	it("menggeser huruf saat kecamatan di tengah dikeluarkan, sama dengan huruf di tabel", () => {
		mount()
		act(() => {
			for (const id of [5, 2, 0]) mapActions.toggleCompare(id)
		})
		act(() => mapActions.toggleCompare(5))
		expect(letterMarkers()).toEqual([
			["A", "Area 2, pilihan A"],
			["B", "Area 0, pilihan B"],
		])
	})

	it("tidak pernah memasang lebih dari tiga huruf", () => {
		mount()
		act(() => {
			for (const id of [1, 2, 3, 4, 5]) mapActions.toggleCompare(id)
		})
		expect(letterMarkers()).toHaveLength(3)
	})

	it("memasang huruf yang sudah dipilih sebelum peta siap begitu peta siap", () => {
		mapActions.toggleCompare(3)
		mapActions.toggleCompare(4)
		renderHook(() => useMapLetters())
		expect(letterMarkers()).toEqual([])
		const controller = makeController()
		act(() => controllerActions.set(controller))
		expect(letterMarkers()).toEqual([
			["A", "Area 3, pilihan A"],
			["B", "Area 4, pilihan B"],
		])
	})

	it("menghapus semua huruf saat pilihan dikosongkan dan memulihkan penanda peringkat", () => {
		mount()
		act(() => {
			mapActions.toggleCompare(3)
			mapActions.toggleCompare(4)
		})
		act(() => mapActions.clearCompare())
		expect(letterMarkers()).toEqual([])
	})

	it("membingkai kecamatan pilihan hanya saat tampilan perbandingan terbuka", () => {
		const controller = mount()
		const fit = controller.map.fitBounds as unknown as { mock: { calls: unknown[] } }
		act(() => {
			mapActions.toggleCompare(3)
			mapActions.toggleCompare(4)
		})
		const before = fit.mock.calls.length
		act(() => mapActions.showCompare())
		expect(fit.mock.calls.length).toBe(before + 1)
		act(() => mapActions.showDetail())
		expect(fit.mock.calls.length).toBe(before + 1)
	})
})

import { act, renderHook } from "@testing-library/react"
import { layerActions } from "@web/routes/peta/_stores/layers-store.ts"
import {
	controllerActions,
	controllerStore,
} from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { makeController } from "@web/test-utils/fake-controller.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { usePetaMap } from "../use-peta-map.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)
vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)
beforeEach(() => {
	mapActions.reset()
	layerActions.reset()
	controllerActions.clear()
	resetRouteApi()
})
function setup(count?: number) {
	const { wrapper } = createPetaWrapper(count)
	return renderHook(() => usePetaMap(), { wrapper })
}

describe("data peta", () => {
	it("mengubah data API menjadi masukan AreaMap", () => {
		const { map } = setup().result.current
		expect(map.areas.features).toHaveLength(30)
		expect(map.fnb.features).toHaveLength(2)
		expect(map.pullers.features).toHaveLength(1)
		expect(map.metrics.kopi[0]?.rank).toBe(1)
		expect(map.metrics.makan[0]?.rank).toBe(30)
		expect(map.mode).toBe("kopi")
		expect(map.controls).toBe("bottom-left")
	})

	it("menjaga referensi data tetap sama antar render agar peta tidak digambar ulang", () => {
		const view = setup()
		const first = view.result.current.map
		view.rerender()
		const second = view.result.current.map
		expect(second.areas).toBe(first.areas)
		expect(second.metrics).toBe(first.metrics)
		expect(second.fnb).toBe(first.fnb)
		expect(second.pullers).toBe(first.pullers)
	})

	it("mengikuti mode dari alamat", () => {
		const view = setup()
		resetRouteApi({ mode: "sebaran" })
		view.rerender()
		expect(view.result.current.map.mode).toBe("sebaran")
	})

	it("tetap berjalan dengan nol kecamatan", () => {
		expect(setup(0).result.current.map.areas.features).toEqual([])
	})
})

describe("pengendali peta", () => {
	it("menyimpan pengendali yang siap ke store dan melepasnya saat tidak dipakai", () => {
		const view = setup()
		const controller = makeController()
		act(() => view.result.current.map.onReady?.(controller))
		expect(controllerStore.get().controller).toBe(controller)
		view.unmount()
		expect(controllerStore.get().controller).toBeNull()
	})

	it("membingkai seluruh Bandung bila belum ada pilihan", () => {
		const controller = makeController()
		const home = vi.spyOn(controller, "home")
		setup()
		act(() => controllerActions.set(controller))
		expect(home).toHaveBeenCalledTimes(1)
	})

	it("memusatkan ke kecamatan dari alamat saat peta siap", () => {
		resetRouteApi({ area: 6 })
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		const home = vi.spyOn(controller, "home")
		setup()
		act(() => controllerActions.set(controller))
		expect(home).not.toHaveBeenCalled()
		expect(select).toHaveBeenCalledWith(6, expect.objectContaining({ fly: true }))
	})

	it("memusatkan peta bila pilihan datang dari daftar atau tombol kembali", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		const view = setup()
		act(() => controllerActions.set(controller))
		resetRouteApi({ area: 3 })
		view.rerender()
		expect(select).toHaveBeenLastCalledWith(3, expect.objectContaining({ fly: true }))
	})

	it("tidak menggeser kamera bila pilihan datang dari klik pada peta", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		const view = setup()
		act(() => controllerActions.set(controller))
		act(() => view.result.current.map.onSelect?.(8))
		resetRouteApi({ area: 8 })
		view.rerender()
		expect(select).toHaveBeenLastCalledWith(8, expect.objectContaining({ fly: false }))
	})

	it("tidak membingkai ulang seluruh Bandung saat pilihan ditutup", () => {
		const controller = makeController()
		const home = vi.spyOn(controller, "home")
		resetRouteApi({ area: 2 })
		const view = setup()
		act(() => controllerActions.set(controller))
		resetRouteApi({})
		view.rerender()
		expect(home).not.toHaveBeenCalled()
	})

	it("menghapus sorotan peta saat pilihan ditutup tanpa menggeser kamera", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		resetRouteApi({ area: 2 })
		const view = setup()
		act(() => controllerActions.set(controller))
		resetRouteApi({})
		view.rerender()
		expect(select).toHaveBeenLastCalledWith(null, expect.objectContaining({ fly: false }))
	})

	it("meneruskan hover dari store ke peta", () => {
		const controller = makeController()
		const hover = vi.spyOn(controller, "hover")
		setup()
		act(() => controllerActions.set(controller))
		act(() => mapActions.setHover(5))
		expect(hover).toHaveBeenLastCalledWith(5)
		act(() => mapActions.setHover(null))
		expect(hover).toHaveBeenLastCalledWith(null)
	})
})

describe("peristiwa dari peta", () => {
	it("mengarahkan klik kecamatan ke alamat", () => {
		const { map } = setup().result.current
		act(() => map.onSelect?.(9))
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
	})

	it("menyimpan hover dari peta", () => {
		const { map } = setup().result.current
		act(() => map.onHover?.(4))
		expect(mapStore.get().hoverAreaId).toBe(4)
	})

	it("menampilkan catatan saat peta jalan gagal dimuat", () => {
		const view = setup()
		expect(view.result.current.note).toBeNull()
		act(() => view.result.current.map.onFallback?.())
		expect(view.result.current.note).toMatch(/Peta jalan tidak termuat/)
	})

	it("menampilkan catatan lain, yang lebih berat, saat modul peta tidak bisa dimuat", () => {
		const view = setup()
		act(() => view.result.current.map.onFallback?.())
		act(() => view.result.current.map.onFailed?.())
		expect(view.result.current.note).toMatch(/Peta belum bisa dimuat/)
		expect(view.result.current.note).toMatch(/Daftar kecamatan tetap bisa dipakai/)
	})
})

describe("lapisan dan huruf perbandingan", () => {
	it("meneruskan lapisan dari store ke peta", () => {
		const view = setup()
		expect(view.result.current.map.layers).toMatchObject({ kafe: true, kampus: false })
		act(() => layerActions.set("kampus", true))
		expect(view.result.current.map.layers?.kampus).toBe(true)
	})

	it("memberi huruf pada kecamatan yang dibandingkan setelah peta siap", () => {
		const controller = makeController()
		const letters = vi.spyOn(controller, "letters")
		const view = setup()
		act(() => view.result.current.map.onReady?.(controller))
		act(() => {
			mapActions.toggleCompare(2)
			mapActions.toggleCompare(5)
		})
		expect(letters).toHaveBeenLastCalledWith([2, 5], undefined)
	})
})

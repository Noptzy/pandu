import { act, renderHook } from "@testing-library/react"
import { layerActions } from "@web/routes/peta/_stores/layers-store.ts"
import { controllerActions } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { makeController } from "@web/test-utils/fake-controller.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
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
	resetRouteApi({ area: 0 })
	mapActions.setQuietArea(0)
})

function ready() {
	const controller = makeController()
	const select = vi.spyOn(controller, "select")
	const home = vi.spyOn(controller, "home")
	const view = renderHook(() => usePetaMap(), { wrapper: createPetaWrapper().wrapper })
	act(() => controllerActions.set(controller))
	return { view, select, home }
}

describe("pilihan bawaan di peta", () => {
	it("disorot sambil membingkai seluruh Bandung, tanpa terbang", () => {
		const { select, home } = ready()
		expect(home).toHaveBeenCalledTimes(1)
		expect(select).toHaveBeenLastCalledWith(0, expect.objectContaining({ fly: false }))
		expect(mapStore.get().quietAreaId).toBeNull()
	})

	it("membuat kamera terbang lagi saat dipilih kembali setelah kecamatan lain", () => {
		const { view, select } = ready()
		resetRouteApi({ area: 4 })
		view.rerender()
		resetRouteApi({ area: 0 })
		view.rerender()
		expect(select).toHaveBeenLastCalledWith(0, expect.objectContaining({ fly: true }))
	})

	it("tidak berlaku untuk kecamatan lain yang datang dari alamat", () => {
		resetRouteApi({ area: 6 })
		const { select, home } = ready()
		expect(home).not.toHaveBeenCalled()
		expect(select).toHaveBeenLastCalledWith(6, expect.objectContaining({ fly: true }))
	})
})

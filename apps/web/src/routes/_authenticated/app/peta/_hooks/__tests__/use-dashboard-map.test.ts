import { act, renderHook } from "@testing-library/react"
import {
	dashboardClient,
	fakeController,
	mockDashboardApi,
	nextSearch,
	resetDashboard,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { controllerStore } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useDashboardMap } from "../use-dashboard-map.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	resetDashboard()
	mockDashboardApi()
})

function setup() {
	const { wrapper } = dashboardClient()
	return renderHook(useDashboardMap, { wrapper })
}

describe("useDashboardMap", () => {
	it("memberi data peta, lapisan prototipe, dan tanpa catatan", () => {
		const { result } = setup()
		expect(result.current.map).toMatchObject({ mode: "kopi", zoom: 11.4, controls: "bottom-left" })
		expect(result.current.map.layers).toMatchObject({ kampus: true, kudapan: false })
		expect(result.current.note).toBeNull()
	})

	it("menampilkan seluruh kota saat pertama dibuka lalu menandai kecamatan sendiri", () => {
		const controller = fakeController()
		setup()
		expect(controller.home).toHaveBeenCalledTimes(1)
		expect(controller.select).toHaveBeenLastCalledWith(3, expect.objectContaining({ fly: false }))
	})

	it("terbang ke kecamatan dari tautan", () => {
		resetDashboard({ area: 7 })
		const controller = fakeController()
		setup()
		expect(controller.home).not.toHaveBeenCalled()
		expect(controller.select).toHaveBeenLastCalledWith(7, expect.objectContaining({ fly: true }))
	})

	it("memilih dari peta tanpa menggeser kamera dan meneruskan huruf perbandingan", () => {
		const controller = fakeController()
		mapActions.toggleCompare(5)
		const { result } = setup()
		act(() => result.current.map.onSelect?.(9))
		expect(controller.select).toHaveBeenCalledWith(9)
		expect(nextSearch()).toEqual({ area: 9 })
		expect(controller.letters).toHaveBeenLastCalledWith([5])
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
	})

	it("memberi catatan saat peta jalan atau peta gagal", () => {
		const { result } = setup()
		act(() => result.current.map.onFallback?.())
		expect(result.current.note).toMatch(/Peta jalan tidak termuat/)
		act(() => result.current.map.onFailed?.())
		expect(result.current.note).toMatch(/Peta belum bisa dimuat/)
	})

	it("membersihkan pengendali dan catatan saat ditinggalkan", () => {
		fakeController()
		const { result, unmount } = setup()
		act(() => result.current.map.onFailed?.())
		unmount()
		expect(controllerStore.get().controller).toBeNull()
		expect(mapStore.get().mapFailed).toBe(false)
	})
})

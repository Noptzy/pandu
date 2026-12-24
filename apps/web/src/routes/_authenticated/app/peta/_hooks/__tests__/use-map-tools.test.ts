import { act, renderHook, waitFor } from "@testing-library/react"
import {
	dashboardClient,
	fakeController,
	mockDashboardApi,
	nextSearch,
	resetDashboard,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { dashboardStore } from "@web/routes/_authenticated/app/peta/_stores/dashboard-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMapTools } from "../use-map-tools.ts"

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
	return renderHook(useMapTools, { wrapper })
}

describe("useMapTools", () => {
	it("mencari paling banyak enam kecamatan", () => {
		const { result } = setup()
		expect(result.current.results).toEqual([])
		act(() => result.current.setSearchText("a"))
		expect(result.current.results).toHaveLength(6)
		expect(result.current.results[0]).toEqual({ id: 0, name: "Kiaracondong", score: "Skor 89" })
	})

	it("menjelaskan nama yang tidak ada", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("<zzz>"))
		expect(result.current.emptyText).toBe('Tidak ada kecamatan bernama "<zzz>"')
		act(() => result.current.onSearchKey({ key: "Enter" }))
		expect(nextSearch()).toBeNull()
	})

	it("memilih hasil pertama dengan Enter, menggeser peta, dan mengosongkan pencarian", () => {
		const controller = fakeController()
		const { result } = setup()
		act(() => result.current.setSearchText("coblong"))
		act(() => result.current.onSearchKey({ key: "Enter" }))
		expect(controller.select).toHaveBeenCalledWith(11, expect.objectContaining({ fly: true }))
		expect(nextSearch()).toEqual({ area: 11 })
		expect(dashboardStore.get().searchText).toBe("")
	})

	it("mengosongkan pencarian dengan Escape", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("cob"))
		act(() => result.current.onSearchKey({ key: "Escape" }))
		expect(result.current.searchText).toBe("")
	})

	it("mengganti warna hanya ke jenis usaha yang dikenal", () => {
		const { result } = setup()
		act(() => result.current.setMode("sebaran"))
		act(() => result.current.setMode("apa"))
		expect(nextSearch()).toBeNull()
		act(() => result.current.setMode("makan"))
		expect(nextSearch()).toEqual({ mode: "makan" })
	})

	it("menampilkan tujuh lapisan dengan jumlah titik dan menyimpan pilihan", async () => {
		const { result } = setup()
		await waitFor(() => expect(result.current.layers).toHaveLength(7))
		expect(result.current.layers[0]).toMatchObject({ key: "kafe", count: "1", selected: true })
		act(() => result.current.setLayer("mal", true))
		act(() => result.current.toggleLayers())
		expect(dashboardStore.get().layers.mal).toBe(true)
		expect(result.current.layersOpen).toBe(true)
	})
})

import { act, renderHook, waitFor } from "@testing-library/react"
import {
	dashboardClient,
	failWith,
	mockDashboardApi,
	resetDashboard,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useCompareTab } from "../use-compare-tab.ts"

const navigate = vi.hoisted(() => vi.fn())

vi.mock("@tanstack/react-router", async (importOriginal) => ({
	...(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(
		await importOriginal<object>(),
	),
	useNavigate: () => navigate,
}))

setupApiServer()

beforeEach(() => {
	resetDashboard()
	mockDashboardApi()
	navigate.mockReset()
})

function setup(ids: number[] = []) {
	for (const id of ids) mapActions.toggleCompare(id)
	const { wrapper } = dashboardClient()
	return renderHook(useCompareTab, { wrapper })
}

describe("useCompareTab", () => {
	it("menjelaskan cara memilih saat belum ada pilihan", () => {
		const { result } = setup()
		expect(result.current.empty?.text).toBe("Buka Rincian sebuah kecamatan lalu tekan Bandingkan.")
		expect(result.current).toMatchObject({ table: null, isLoading: false, problem: null })
	})

	it("menyebut satu kecamatan yang sudah dipilih", () => {
		const { result } = setup([1])
		expect(result.current.empty?.text).toMatch(/^Bojongloa Kaler sudah dipilih\./)
	})

	it("menyusun tabel untuk dua kecamatan dan bisa mengeluarkannya", async () => {
		const { result } = setup([15, 1])
		await waitFor(() => expect(result.current.table?.columns).toHaveLength(2))
		act(() => result.current.remove(15))
		expect(mapStore.get().compareIds).toEqual([1])
		expect(result.current.table).toBeNull()
	})

	it("membuka asisten dengan pertanyaan berisi nama kecamatan", () => {
		const { result } = setup([15, 1])
		act(() => result.current.ask())
		expect(navigate).toHaveBeenCalledWith({
			to: "/app/chat",
			search: { tanya: expect.stringContaining("Andir dan Bojongloa Kaler untuk kedai kopi") },
		})
	})

	it("memberi jalan keluar saat perbandingan gagal", async () => {
		const { result } = setup([15, 1])
		failWith("get", "/api/areas/compare", 404)
		await waitFor(() => expect(result.current.problem).not.toBeNull())
		act(() => result.current.problem?.onReset?.())
		expect(mapStore.get().compareIds).toEqual([])
	})
})

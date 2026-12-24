import { act, renderHook, waitFor } from "@testing-library/react"
import { clearToasts, useToasts } from "@web/components/ui"
import {
	dashboardClient,
	failWith,
	mockDashboardApi,
	resetDashboard,
	watchlistItem,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useDetailTab } from "../use-detail-tab.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	resetDashboard()
	clearToasts()
})

function setup(watchlist: ReturnType<typeof watchlistItem>[] = []) {
	const api = mockDashboardApi({ watchlist })
	const { wrapper } = dashboardClient({ watchlist })
	const hook = renderHook(() => ({ tab: useDetailTab(), toasts: useToasts().items }), { wrapper })
	return { api, ...hook }
}

describe("useDetailTab", () => {
	it("menyusun rincian kecamatan sendiri", async () => {
		const { result } = setup()
		expect(result.current.tab.header?.title).toBe("Cibeunying Kidul")
		expect(result.current.tab.isLoading).toBe(true)
		await waitFor(() => expect(result.current.tab.body).not.toBeNull())
		expect(result.current.tab.body?.sentence).toContain("calon pelanggan")
	})

	it("menyimpan sekali dan memberi tahu pemilik", async () => {
		const { result, api } = setup()
		act(() => result.current.tab.save.press())
		await waitFor(() => expect(result.current.tab.save.disabled).toBe(true))
		act(() => result.current.tab.save.press())
		expect(api.saved).toHaveLength(1)
		expect(result.current.toasts[0]).toMatchObject({ kind: "success" })
	})

	it("menandai area yang sudah ada di incaran untuk jenis usaha yang sama", async () => {
		const { result, api } = setup([watchlistItem({ areaId: 3 })])
		await waitFor(() => expect(result.current.tab.save.label).toBe("Sudah di incaran"))
		act(() => result.current.tab.save.press())
		expect(api.saved).toEqual([])
	})

	it.each([
		[409, "info", "Sudah ada di incaran"],
		[500, "danger", "Belum bisa disimpan"],
	])("menjelaskan jawaban %i dengan bahasa biasa", async (status, kind, title) => {
		const { result } = setup()
		failWith("post", "/api/watchlist", status)
		act(() => result.current.tab.save.press())
		await waitFor(() => expect(result.current.toasts).toHaveLength(1))
		expect(result.current.toasts[0]).toMatchObject({ kind, title })
		expect(JSON.stringify(result.current.toasts)).not.toContain("Rincian dari server")
	})

	it("menolak kecamatan keempat dengan petunjuk", () => {
		for (const id of [0, 1, 2]) mapActions.toggleCompare(id)
		const { result } = setup()
		act(() => result.current.tab.compare.toggle())
		expect(mapStore.get().compareIds).toEqual([0, 1, 2])
		expect(result.current.toasts[0]?.title).toBe("Maksimal 3 kecamatan")
	})

	it("menandai kecamatan yang sedang dibandingkan", () => {
		const { result } = setup()
		act(() => result.current.tab.compare.toggle())
		expect(result.current.tab.compare).toMatchObject({
			pressed: true,
			label: "Sedang dibandingkan",
		})
	})

	it("menjelaskan nomor kecamatan yang tidak ada", () => {
		resetDashboard({ area: 99 })
		const { result } = setup()
		expect(result.current.tab.missing?.title).toBe("Kecamatan di tautan ini tidak ada")
		expect(result.current.tab).toMatchObject({ header: null, isLoading: false, problem: null })
	})

	it("memberi tombol coba lagi saat rincian gagal", async () => {
		const { result } = setup()
		failWith("get", "/api/areas/:id", 500)
		await waitFor(() => expect(result.current.tab.problem?.onRetry).not.toBeNull(), {
			timeout: 4000,
		})
	})
})

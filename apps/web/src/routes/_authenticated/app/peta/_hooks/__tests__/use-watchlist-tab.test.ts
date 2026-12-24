import { act, renderHook, waitFor } from "@testing-library/react"
import {
	dashboardClient,
	failWith,
	fakeController,
	mockDashboardApi,
	nextSearch,
	resetDashboard,
	watchlistItem,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { dashboardStore } from "@web/routes/_authenticated/app/peta/_stores/dashboard-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useWatchlistTab } from "../use-watchlist-tab.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => resetDashboard())

function setup(watchlist = [watchlistItem({ profile: "makan" })]) {
	mockDashboardApi({ watchlist })
	const { wrapper, queryClient } = dashboardClient({ watchlist })
	return { queryClient, wrapper, ...renderHook(useWatchlistTab, { wrapper }) }
}

describe("useWatchlistTab", () => {
	it("menampilkan baris tersimpan", () => {
		const { result } = setup()
		expect(result.current.rows).toHaveLength(1)
		expect(result.current).toMatchObject({ isEmpty: false, isLoading: false, problem: null })
	})

	it("menandai daftar kosong", () => {
		const { result } = setup([])
		expect(result.current.isEmpty).toBe(true)
	})

	it("membuka area dengan jenis usaha yang tersimpan", () => {
		const controller = fakeController()
		const { result } = setup()
		act(() => {
			const [row] = result.current.rows
			if (row) result.current.open(row)
		})
		expect(controller.select).toHaveBeenCalledWith(11, expect.objectContaining({ fly: true }))
		expect(nextSearch({ tab: "incaran" })).toEqual({ area: 11, mode: "makan" })
	})

	it("hanya meminta konfirmasi, belum menghapus", () => {
		const { result } = setup()
		act(() => {
			const [row] = result.current.rows
			if (row) result.current.askRemove(row)
		})
		expect(dashboardStore.get().removal).toEqual({ id: "w-1", areaName: "Coblong" })
		expect(result.current.rows).toHaveLength(1)
	})

	it("memberi tombol coba lagi saat daftar gagal dimuat", async () => {
		const { queryClient, wrapper } = setup([])
		failWith("get", "/api/watchlist", 404)
		queryClient.removeQueries({ queryKey: ["watchlist"] })
		const { result } = renderHook(useWatchlistTab, { wrapper })
		await waitFor(() =>
			expect(result.current.problem?.title).toBe("Daftar incaran belum bisa dimuat"),
		)
		expect(result.current.isEmpty).toBe(false)
	})
})

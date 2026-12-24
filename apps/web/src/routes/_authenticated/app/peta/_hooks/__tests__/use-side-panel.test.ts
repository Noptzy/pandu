import { act, renderHook } from "@testing-library/react"
import {
	dashboardClient,
	mockDashboardApi,
	nextSearch,
	resetDashboard,
	watchlistItem,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSidePanel } from "../use-side-panel.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => resetDashboard())

function setup(watchlist = [watchlistItem()]) {
	mockDashboardApi({ watchlist })
	const { wrapper } = dashboardClient({ watchlist })
	return renderHook(useSidePanel, { wrapper })
}

describe("useSidePanel", () => {
	it("memberi tiga tab dengan jumlah hanya bila ada isinya", () => {
		const { result } = setup()
		expect(result.current.tabs).toEqual([
			{ id: "rincian", label: "Rincian", count: null },
			{ id: "incaran", label: "Incaran", count: 1 },
			{ id: "banding", label: "Bandingkan", count: null },
		])
	})

	it("melebar hanya di tab bandingkan dengan dua kecamatan atau lebih", () => {
		resetDashboard({ tab: "banding" })
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(1)
		})
		expect(result.current.isWide).toBe(false)
		act(() => {
			mapActions.toggleCompare(2)
		})
		expect(result.current.isWide).toBe(true)
	})

	it("mengabaikan tab tak dikenal", () => {
		const { result } = setup([])
		act(() => result.current.changeTab("hapus"))
		expect(nextSearch()).toBeNull()
		act(() => result.current.changeTab("incaran"))
		expect(nextSearch()).toEqual({ tab: "incaran" })
	})

	it("menutup dan membuka lagi panel", () => {
		const { result } = setup([])
		act(() => result.current.close())
		expect(result.current.closed).toBe(true)
		act(() => result.current.reopen())
		expect(result.current.closed).toBe(false)
	})
})

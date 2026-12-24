import { act, renderHook, waitFor } from "@testing-library/react"
import {
	BUSINESS,
	dashboardClient,
	mockDashboardApi,
	nextSearch,
	resetDashboard,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import {
	dashboardActions,
	dashboardStore,
} from "@web/routes/_authenticated/app/peta/_stores/dashboard-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useDashboardView } from "../use-dashboard-view.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	resetDashboard()
	mockDashboardApi()
})

function setup(business = BUSINESS) {
	const { wrapper } = dashboardClient({ business })
	return renderHook(useDashboardView, { wrapper })
}

describe("useDashboardView", () => {
	it("memakai jenis usaha dan kecamatan milik sendiri tanpa parameter", () => {
		const { result } = setup({ ...BUSINESS, fnbType: "makan" })
		expect(result.current).toMatchObject({
			mode: "makan",
			areaId: 3,
			tab: "rincian",
			isChosen: false,
		})
	})

	it("mengutamakan pilihan di alamat", () => {
		resetDashboard({ area: 7, mode: "makan", tab: "incaran" })
		const { result } = setup()
		expect(result.current).toMatchObject({
			mode: "makan",
			areaId: 7,
			tab: "incaran",
			isChosen: true,
		})
	})

	it("membuka kecamatan dengan membuka panel dan kembali ke tab rincian", () => {
		dashboardActions.closePanel()
		const { result } = setup()
		act(() => result.current.showArea(9))
		expect(nextSearch({ tab: "incaran" })).toEqual({ area: 9 })
		expect(dashboardStore.get().panelClosed).toBe(false)
	})

	it("menulis jenis usaha hanya saat berbeda dari usaha sendiri", () => {
		const { result } = setup()
		act(() => result.current.showArea(9, "makan"))
		expect(nextSearch()).toEqual({ area: 9, mode: "makan" })
		act(() => result.current.showArea(9, "kopi"))
		expect(nextSearch({ mode: "makan" })).toEqual({ area: 9 })
	})

	it("menghapus parameter tab rincian dan pilihan area", () => {
		const { result } = setup()
		act(() => result.current.setTab("rincian"))
		expect(nextSearch({ tab: "banding" })).toEqual({})
		act(() => result.current.setTab("banding"))
		expect(nextSearch()).toEqual({ tab: "banding" })
		act(() => result.current.clearArea())
		expect(nextSearch({ area: 99 })).toEqual({})
		act(() => result.current.setMode("makan"))
		expect(nextSearch()).toEqual({ mode: "makan" })
	})

	it("tetap memilih peringkat teratas saat profil usaha gagal dimuat", async () => {
		const { failWith } = await import(
			"@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
		)
		failWith("get", "/api/business", 404)
		const client = dashboardClient()
		client.queryClient.removeQueries({ queryKey: ["business"] })
		const { result } = renderHook(useDashboardView, { wrapper: client.wrapper })
		expect(result.current.isDeciding).toBe(true)
		await waitFor(() => expect(result.current.areaId).toBe(0))
		expect(result.current.isDeciding).toBe(false)
	})
})

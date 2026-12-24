import { act, renderHook } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { usePetaView } from "../use-peta-view.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

describe("usePetaView", () => {
	it("memakai kedai kopi tanpa kecamatan untuk alamat kosong", () => {
		expect(renderHook(() => usePetaView()).result.current).toEqual({
			mode: "kopi",
			areaId: null,
			profile: "kopi",
		})
	})

	it("membaca mode dan kecamatan langsung dari alamat, termasuk nomor 0", () => {
		resetRouteApi({ mode: "makan", area: 0 })
		expect(renderHook(() => usePetaView()).result.current).toEqual({
			mode: "makan",
			areaId: 0,
			profile: "makan",
		})
	})

	it("mengikuti perubahan alamat tanpa salinan di store", () => {
		const view = renderHook(() => usePetaView())
		resetRouteApi({ area: 9, mode: "makan" })
		view.rerender()
		expect(view.result.current).toMatchObject({ mode: "makan", areaId: 9 })
		resetRouteApi({})
		view.rerender()
		expect(view.result.current).toMatchObject({ mode: "kopi", areaId: null })
	})

	it("memakai profil yang diingat untuk mode kepadatan", () => {
		resetRouteApi({ mode: "sebaran" })
		const view = renderHook(() => usePetaView())
		expect(view.result.current.profile).toBe("kopi")
		act(() => mapActions.rememberProfile("makan"))
		expect(view.result.current).toMatchObject({ mode: "sebaran", profile: "makan" })
	})

	it("tidak terpengaruh profil yang diingat saat mode kopi atau makan", () => {
		mapActions.rememberProfile("makan")
		resetRouteApi({ mode: "kopi" })
		expect(renderHook(() => usePetaView()).result.current.profile).toBe("kopi")
	})
})

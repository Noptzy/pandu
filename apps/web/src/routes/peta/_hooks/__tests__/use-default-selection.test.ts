import { renderHook } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useDefaultSelection } from "../use-default-selection.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

afterEach(() => vi.unstubAllGlobals())

function setup(count?: number) {
	return renderHook(() => useDefaultSelection(), { wrapper: createPetaWrapper(count).wrapper })
}

function chosenSearch(previous: Record<string, unknown> = {}) {
	return routeApiState.navigate.mock.calls[0]?.[0].search(previous)
}

describe("useDefaultSelection", () => {
	it.each([
		["kedai kopi", {}, 0],
		["warung makan", { mode: "makan" }, 29],
		["kepadatan", { mode: "sebaran" }, 0],
	])("membuka peringkat satu %s tanpa menambah riwayat", (_name, search, top) => {
		resetRouteApi(search)
		setup()
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
		expect(routeApiState.navigate.mock.calls[0]?.[0].replace).toBe(true)
		expect(chosenSearch({ tanya: "kopi" })).toEqual({ tanya: "kopi", area: top })
		expect(mapStore.get().quietAreaId).toBe(top)
	})

	it("menghormati kecamatan yang sudah ada di alamat, termasuk nomor 0 dan yang tidak dikenal", () => {
		for (const area of [0, 11, 999]) {
			resetRouteApi({ area })
			setup()
			expect(routeApiState.navigate).not.toHaveBeenCalled()
		}
		expect(mapStore.get().quietAreaId).toBeNull()
	})

	it("tidak membuka apa pun di layar ponsel", () => {
		vi.stubGlobal("innerWidth", 375)
		setup()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("tidak membuka apa pun bila daftar kecamatan kosong", () => {
		setup(0)
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("tidak membuka lagi setelah pengguna menutup kartunya", () => {
		const view = setup()
		resetRouteApi({ area: 0 })
		view.rerender()
		resetRouteApi({})
		view.rerender()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})

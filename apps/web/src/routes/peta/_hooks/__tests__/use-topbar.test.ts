import { act, renderHook } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useTopbar } from "../use-topbar.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

function setup(count?: number) {
	const { wrapper } = createPetaWrapper(count)
	return renderHook(() => useTopbar(), { wrapper })
}

describe("useTopbar", () => {
	it("menulis judul halaman", () => {
		expect(setup().result.current.title).toBe("Peta F&B Kota Bandung")
	})

	it("menawarkan tiga mode dan menandai yang aktif", () => {
		const { result, rerender } = setup()
		expect(result.current.modeItems.map((item) => item.label)).toEqual([
			"Skor kedai kopi",
			"Skor warung makan",
			"Kepadatan F&B",
		])
		resetRouteApi({ mode: "makan" })
		rerender()
		expect(result.current.mode).toBe("makan")
	})

	it("mengganti mode lewat alamat", () => {
		const { result } = setup()
		act(() => result.current.setMode("sebaran"))
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({})).toEqual({ mode: "sebaran" })
	})

	it("membuka laci Cara menilai", () => {
		const { result } = setup()
		act(() => result.current.openMethod())
		expect(mapStore.get().methodOpen).toBe(true)
	})
})

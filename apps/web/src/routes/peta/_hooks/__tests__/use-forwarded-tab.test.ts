import { renderHook } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useForwardedTab } from "../use-forwarded-tab.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

describe("useForwardedTab", () => {
	it("membuka tab asisten saat alamat membawa pertanyaan", () => {
		resetRouteApi({ tanya: "Cari area" })
		renderHook(() => useForwardedTab())
		expect(mapStore.get().tab).toBe("asisten")
	})

	it("membiarkan tab Jelajah tanpa pertanyaan", () => {
		renderHook(() => useForwardedTab())
		expect(mapStore.get().tab).toBe("jelajah")
	})
})

import { renderHook } from "@testing-library/react"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useProductionSearch } from "../use-production-search.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

describe("useProductionSearch", () => {
	beforeEach(() => resetRouteApi())

	it("memakai tab prioritas bila alamat tidak menyebut tab", () => {
		expect(renderHook(useProductionSearch).result.current.tab).toBe("prioritas")
	})

	it("membaca tab dari alamat", () => {
		resetRouteApi({ tab: "bobot" })
		expect(renderHook(useProductionSearch).result.current.tab).toBe("bobot")
	})

	it("membuka tab dengan membuang saringan lama", () => {
		const { result } = renderHook(useProductionSearch)
		result.current.openTab("menu")
		result.current.openTab("prioritas")
		expect(routeApiState.navigate.mock.calls).toEqual([
			[{ search: { tab: "menu" } }],
			[{ search: {} }],
		])
	})

	it("menambal saringan tanpa menambah riwayat", () => {
		const { result } = renderHook(useProductionSearch)
		result.current.patch({ q: "kopi" })
		const [call] = routeApiState.navigate.mock.calls[0] ?? []
		expect(call.replace).toBe(true)
		expect(call.search({ tab: "menu" })).toEqual({ tab: "menu", q: "kopi" })
	})
})

import { act, configure, waitFor } from "@testing-library/react"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSaleMenu } from "../use-sale-menu.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => resetSearch({ tab: "penjualan" }))

const mount = () => mountHook(useSaleMenu, createTestQueryClient())

describe("useSaleMenu", () => {
	it("memberi daftar menu", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([menuItem()]))))
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("ready"))
	})

	it("mengarahkan ke tab Menu saat kosong", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([]))))
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("empty"))
		act(() => hook.value().openMenuTab())
		expect(searchNow()).toEqual({ tab: "menu" })
	})

	it("melaporkan gagal", async () => {
		apiServer.use(
			http.get("/api/menu", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("failed"), { timeout: 5000 })
	})
})

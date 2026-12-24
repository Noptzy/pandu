import { configure, waitFor } from "@testing-library/react"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { pageOf, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSalesList } from "../use-sales-list.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => {
	resetSearch({ tab: "penjualan" })
	apiServer.use(
		http.get("/api/sales/duplicates", () =>
			HttpResponse.json({ data: { count: 1, rows: [sale({ id: "sale-2" })] } }),
		),
	)
})

const mount = () => mountHook(useSalesList, createTestQueryClient())

describe("useSalesList", () => {
	it("menandai baris ganda dan menghitung total", async () => {
		apiServer.use(
			http.get("/api/sales", () =>
				HttpResponse.json(pageOf([sale(), sale({ id: "sale-2" })], { totalItems: 412 })),
			),
		)
		const hook = await mount()
		await waitFor(() => expect(hook.value().rows[1]?.isDuplicate).toBe(true))
		expect(hook.value().rows[0]?.isDuplicate).toBe(false)
		expect(hook.value().subtitle).toBe("412 baris, yang terbaru di atas")
	})

	it("menangani daftar kosong", async () => {
		apiServer.use(http.get("/api/sales", () => HttpResponse.json(pageOf([]))))
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("empty"))
		expect(hook.value().subtitle).toBe("Catatan barang yang sudah terjual")
	})

	it("kembali dari halaman yang sudah kosong", async () => {
		resetSearch({ tab: "penjualan", halaman: 4 })
		apiServer.use(http.get("/api/sales", () => HttpResponse.json(pageOf([], { page: 4 }))))
		await mount()
		await waitFor(() => expect(searchNow().halaman).toBeUndefined())
	})

	it("melaporkan gagal", async () => {
		apiServer.use(
			http.get("/api/sales", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("failed"), { timeout: 5000 })
	})
})

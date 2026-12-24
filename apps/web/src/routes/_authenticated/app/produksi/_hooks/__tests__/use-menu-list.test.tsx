import { configure, waitFor } from "@testing-library/react"
import { problemResponse, REQUEST_ID } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMenuList } from "../use-menu-list.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => resetSearch({ tab: "menu" }))

const serve = (body: object) => apiServer.use(http.get("/api/menu", () => HttpResponse.json(body)))

const mount = () => mountHook(useMenuList, createTestQueryClient())

describe("useMenuList", () => {
	it("menyiapkan baris dan penomoran", async () => {
		serve(pageOf([menuItem()]))
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("ready"))
		expect(hook.value().rows[0]?.price).toBe("Rp22.000")
		expect(hook.value().pager?.summary).toBe("Menampilkan 1 sampai 1 dari 1 menu")
		expect(hook.value().isFiltered).toBe(false)
	})

	it("membedakan daftar kosong karena filter", async () => {
		resetSearch({ tab: "menu", q: "zz" })
		serve(pageOf([]))
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("empty"))
		expect(hook.value().isFiltered).toBe(true)
	})

	it("kembali ke halaman pertama bila halamannya sudah kosong", async () => {
		resetSearch({ tab: "menu", halaman: 9 })
		apiServer.use(
			http.get("/api/menu", ({ request }) => {
				const page = Number(new URL(request.url).searchParams.get("page"))
				return HttpResponse.json(pageOf(page === 1 ? [menuItem()] : [], { page }))
			}),
		)
		const hook = await mount()
		await waitFor(() => expect(searchNow().halaman).toBeUndefined())
		await waitFor(() => expect(hook.value().status).toBe("ready"))
	})

	it("melaporkan gagal dengan kode bantuan", async () => {
		apiServer.use(
			http.get("/api/menu", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		const hook = await mount()
		await waitFor(() => expect(hook.value().status).toBe("failed"), { timeout: 5000 })
		expect(hook.value().failure.helpCode).toBe(REQUEST_ID)
	})
})

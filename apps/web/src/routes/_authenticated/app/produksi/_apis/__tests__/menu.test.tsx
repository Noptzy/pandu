import { configure } from "@testing-library/react"
import { queryKeys } from "@web/libs/api"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { menuOptionsQueryOptions, useDeleteMenu, useSaveMenu } from "../menu.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

describe("menuOptionsQueryOptions", () => {
	it("mengambil semua halaman menu", async () => {
		apiServer.use(
			http.get("/api/menu", ({ request }) => {
				const page = Number(new URL(request.url).searchParams.get("page"))
				const items = [menuItem({ id: `menu-${page}` })]
				return HttpResponse.json(pageOf(items, { page, hasNext: page < 3 }))
			}),
		)
		const client = createTestQueryClient()
		const items = await client.fetchQuery(menuOptionsQueryOptions())
		expect(items.map((item) => item.id)).toEqual(["menu-1", "menu-2", "menu-3"])
	})
})

describe("mutasi menu", () => {
	it("menambah lewat POST dan mengubah lewat PATCH", async () => {
		const seen: string[] = []
		apiServer.use(
			http.post("/api/menu", () => {
				seen.push("post")
				return HttpResponse.json({ data: menuItem() }, { status: 201 })
			}),
			http.patch("/api/menu/:id", ({ params }) => {
				seen.push(`patch ${params.id}`)
				return HttpResponse.json({ data: menuItem() })
			}),
		)
		const hook = await mountHook(useSaveMenu, createTestQueryClient())
		const payload = { name: "A", price: 2, cost: 1, stock: 0, shelfLifeDays: 1 }
		await hook.value().mutateAsync({ id: null, payload })
		await hook.value().mutateAsync({ id: "menu-9", payload })
		expect(seen).toEqual(["post", "patch menu-9"])
	})

	it("menyegarkan menu, penjualan, dan prioritas setelah menghapus", async () => {
		apiServer.use(http.delete("/api/menu/:id", () => new HttpResponse(null, { status: 204 })))
		const client = createTestQueryClient()
		const invalidate = vi.spyOn(client, "invalidateQueries")
		const hook = await mountHook(useDeleteMenu, client)
		await hook.value().mutateAsync("menu-1")
		expect(invalidate.mock.calls.map(([filter]) => filter?.queryKey)).toEqual([
			queryKeys.menu.all,
			queryKeys.sales.all,
			queryKeys.production.all,
		])
	})
})

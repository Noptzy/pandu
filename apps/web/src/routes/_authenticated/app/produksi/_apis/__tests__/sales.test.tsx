import { configure } from "@testing-library/react"
import { queryKeys } from "@web/libs/api"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import {
	duplicatesQueryOptions,
	useCommitImport,
	useCreateSale,
	useRequestRemoval,
} from "../sales.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

describe("data penjualan", () => {
	it("membaca daftar ganda", async () => {
		apiServer.use(
			http.get("/api/sales/duplicates", () => HttpResponse.json({ data: { count: 0, rows: [] } })),
		)
		const found = await createTestQueryClient().fetchQuery(duplicatesQueryOptions())
		expect(found).toEqual({ count: 0, rows: [] })
	})

	it("menyimpan impor memakai token lalu menyegarkan data", async () => {
		let body: unknown = null
		apiServer.use(
			http.post("/api/sales/import", async ({ request }) => {
				body = await request.json()
				return HttpResponse.json({ data: { imported: 2 } })
			}),
		)
		const client = createTestQueryClient()
		const invalidate = vi.spyOn(client, "invalidateQueries")
		const hook = await mountHook(useCommitImport, client)
		await expect(hook.value().mutateAsync("t-1")).resolves.toEqual({ imported: 2 })
		expect(body).toEqual({ token: "t-1" })
		expect(invalidate.mock.calls[0]?.[0]?.queryKey).toEqual(queryKeys.sales.all)
	})

	it("permintaan hapus hanya menyegarkan persetujuan", async () => {
		apiServer.use(
			http.post("/api/sales/duplicates/removal-request", () =>
				HttpResponse.json({ data: { id: "a" } }, { status: 201 }),
			),
		)
		const client = createTestQueryClient()
		const invalidate = vi.spyOn(client, "invalidateQueries")
		const hook = await mountHook(useRequestRemoval, client)
		await hook.value().mutateAsync()
		expect(invalidate.mock.calls.map(([filter]) => filter?.queryKey)).toEqual([
			queryKeys.approvals.all,
		])
	})

	it("mengirim ulang penjualan yang terputus dengan kunci yang sama", async () => {
		const keys: (string | null)[] = []
		apiServer.use(
			http.post("/api/sales", ({ request }) => {
				keys.push(request.headers.get("Idempotency-Key"))
				if (keys.length === 1) return HttpResponse.error()
				return HttpResponse.json({ data: { id: "s-1" } }, { status: 201 })
			}),
		)
		const hook = await mountHook(useCreateSale, createTestQueryClient())
		const sale = { menuItemId: "m-1", date: "2026-12-17", quantity: 1, revenue: 1000 }
		await expect(hook.value().mutateAsync(sale)).rejects.toThrow()
		await hook.value().mutateAsync(sale)
		await hook.value().mutateAsync(sale)
		expect(keys[0]).toMatch(/^[0-9a-f-]{36}$/)
		expect(keys[1]).toBe(keys[0])
		expect(keys[2]).not.toBe(keys[0])
	})
})

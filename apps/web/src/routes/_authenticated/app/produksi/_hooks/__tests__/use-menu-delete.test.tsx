import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMenuDelete } from "../use-menu-delete.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => clearToasts())

const mount = (onClose: () => void, item = menuItem()) =>
	mountHook(() => useMenuDelete(item, onClose), createTestQueryClient())

describe("useMenuDelete", () => {
	it("memperingatkan bahwa penjualan ikut terhapus", async () => {
		const hook = await mount(vi.fn())
		expect(hook.value().warning).toContain("ikut terhapus (30 catatan")
	})

	it("tidak menyebut jumlah bila belum pernah terjual", async () => {
		const hook = await mount(vi.fn(), menuItem({ salesCount: 0 }))
		expect(hook.value().warning).not.toContain("(")
	})

	it("menutup setelah terhapus", async () => {
		apiServer.use(http.delete("/api/menu/:id", () => new HttpResponse(null, { status: 204 })))
		const onClose = vi.fn()
		const hook = await mount(onClose)
		act(() => hook.value().confirm())
		await waitFor(() => expect(onClose).toHaveBeenCalledOnce())
	})

	it("tetap terbuka saat gagal", async () => {
		apiServer.use(
			http.delete("/api/menu/:id", () => problemResponse({ status: 404, code: "NOT_FOUND" })),
		)
		const onClose = vi.fn()
		const hook = await mount(onClose)
		act(() => hook.value().confirm())
		await waitFor(() => expect(toastStore.get().items[0]?.title).toBe("Menu belum dihapus"))
		expect(onClose).not.toHaveBeenCalled()
		act(() => hook.value().changeOpen(false))
		expect(onClose).toHaveBeenCalledOnce()
	})
})

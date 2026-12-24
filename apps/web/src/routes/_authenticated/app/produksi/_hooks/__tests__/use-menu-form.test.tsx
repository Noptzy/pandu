import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMenuForm } from "../use-menu-form.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => clearToasts())

const mount = (item = menuItem(), onSaved = vi.fn()) =>
	mountHook(() => useMenuForm(item, onSaved), createTestQueryClient())

describe("useMenuForm", () => {
	it("masuk ke langkah periksa hanya bila isian benar", async () => {
		const hook = await mount()
		act(() => hook.value().form.setFieldValue("cost", "99000"))
		await act(() => hook.value().form.handleSubmit())
		expect(hook.value().isReview).toBe(false)
		act(() => hook.value().form.setFieldValue("cost", "9000"))
		await act(() => hook.value().form.handleSubmit())
		expect(hook.value().isReview).toBe(true)
		act(() => hook.value().back())
		expect(hook.value().isReview).toBe(false)
	})

	it("menyimpan lalu menutup", async () => {
		apiServer.use(http.patch("/api/menu/:id", () => HttpResponse.json({ data: menuItem() })))
		const onSaved = vi.fn()
		const hook = await mount(menuItem(), onSaved)
		act(() => hook.value().confirm())
		await waitFor(() => expect(onSaved).toHaveBeenCalledOnce())
		expect(toastStore.get().items[0]?.title).toBe("Es Kopi Susu diperbarui")
	})

	it("kembali ke isian saat nama sudah dipakai", async () => {
		apiServer.use(
			http.patch("/api/menu/:id", () =>
				HttpResponse.json(
					{ code: "CONFLICT", errors: [{ location: "body.name", code: "NAME_TAKEN" }] },
					{ status: 409 },
				),
			),
		)
		const onSaved = vi.fn()
		const hook = await mount(menuItem(), onSaved)
		await act(() => hook.value().form.handleSubmit())
		act(() => hook.value().confirm())
		await waitFor(() => expect(hook.value().isReview).toBe(false))
		expect(toastStore.get().items[0]).toMatchObject({ kind: "danger" })
		expect(onSaved).not.toHaveBeenCalled()
	})
})

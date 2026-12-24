import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSaleForm } from "../use-sale-form.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => clearToasts())

const mount = (onSaved: () => void) =>
	mountHook(() => useSaleForm([menuItem()], onSaved), createTestQueryClient())

async function filled(onSaved: () => void) {
	const hook = await mount(onSaved)
	act(() => {
		hook.value().form.setFieldValue("menuItemId", "menu-1")
		hook.value().form.setFieldValue("quantity", "3")
		hook.value().changeQuantity("3")
	})
	return hook
}

describe("useSaleForm", () => {
	it("mengisi pendapatan otomatis sampai pemilik mengetiknya sendiri", async () => {
		const hook = await filled(vi.fn())
		expect(hook.value().form.getFieldValue("revenue")).toBe("66000")
		act(() => hook.value().typeRevenue("60000"))
		act(() => hook.value().changeQuantity("5"))
		expect(hook.value().form.getFieldValue("revenue")).toBe("66000")
	})

	it("tidak mengirim formulir kosong", async () => {
		const onSaved = vi.fn()
		const hook = await mount(onSaved)
		await act(() => hook.value().form.handleSubmit())
		expect(onSaved).not.toHaveBeenCalled()
		expect(toastStore.get().items[0]?.title).toContain("Periksa")
	})

	it("menyimpan lalu menutup", async () => {
		apiServer.use(
			http.post("/api/sales", () => HttpResponse.json({ data: sale() }, { status: 201 })),
		)
		const onSaved = vi.fn()
		const hook = await filled(onSaved)
		await act(() => hook.value().form.handleSubmit())
		await waitFor(() => expect(onSaved).toHaveBeenCalledOnce())
	})

	it("tetap terbuka saat menu sudah tidak ada", async () => {
		apiServer.use(
			http.post("/api/sales", () =>
				problemResponse({
					status: 422,
					code: "VALIDATION_FAILED",
					errors: [{ location: "body.menuItemId", code: "MENU_ITEM_UNKNOWN", detail: "x" }],
				}),
			),
		)
		const onSaved = vi.fn()
		const hook = await filled(onSaved)
		await act(() => hook.value().form.handleSubmit())
		expect(onSaved).not.toHaveBeenCalled()
		expect(toastStore.get().items[0]?.text).toContain("tidak ada di daftarmu")
	})
})

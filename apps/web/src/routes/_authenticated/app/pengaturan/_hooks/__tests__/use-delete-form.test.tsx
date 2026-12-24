import { act, waitFor } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import {
	closeDeleteDialog,
	deleteDialogStore,
	openDeleteDialog,
} from "@web/routes/_authenticated/app/pengaturan/_stores/delete-dialog-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockFieldErrors, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { useDeleteForm } from "../use-delete-form.ts"

setupApiServer()
afterEach(() => {
	closeDeleteDialog()
	clearToasts()
})

const PATH = "/api/business"

function gone() {
	return new HttpResponse(null, { status: 204 })
}

async function mount() {
	const hook = await mountHook(() => useDeleteForm("Kopi Senja"), createTestQueryClient())
	const type = (value: string) => act(() => hook.value().form.setFieldValue("confirmName", value))
	const submit = () => act(() => hook.value().form.handleSubmit())
	return { hook, type, submit }
}

describe("useDeleteForm", () => {
	it("baru mengizinkan hapus setelah namanya persis", async () => {
		const { hook, type } = await mount()
		expect(hook.value().label).toBe("Ketik Kopi Senja persis untuk memastikan")
		expect(hook.value().matches).toBe(false)
		type("Kopi senja")
		expect(hook.value().matches).toBe(false)
		type("Kopi Senja")
		expect(hook.value().matches).toBe(true)
	})

	it("tidak mengirim apa pun saat namanya salah", async () => {
		const seen = recordBodies("delete", PATH, gone)
		const { type, submit } = await mount()
		type("Kopi")
		await submit()
		expect(seen.bodies).toEqual([])
	})

	it("menghapus, menutup dialog, lalu pindah ke halaman masuk", async () => {
		const seen = recordBodies("delete", PATH, gone)
		openDeleteDialog()
		const { hook, type, submit } = await mount()
		type("  Kopi Senja ")
		await submit()
		expect(seen.bodies).toEqual([{ confirmName: "Kopi Senja" }])
		expect(deleteDialogStore.get().isOpen).toBe(false)
		await waitFor(() => expect(hook.router.state.location.pathname).toBe("/masuk"))
	})

	it("tetap terbuka saat server menolak", async () => {
		mockFieldErrors("delete", PATH, 422, "VALIDATION_FAILED", [
			{ location: "body.confirmName", code: "CONFIRM_MISMATCH" },
		])
		openDeleteDialog()
		const { hook, type, submit } = await mount()
		type("Kopi Senja")
		await submit()
		expect(deleteDialogStore.get().isOpen).toBe(true)
		expect(hook.router.state.location.pathname).toBe("/")
	})
})

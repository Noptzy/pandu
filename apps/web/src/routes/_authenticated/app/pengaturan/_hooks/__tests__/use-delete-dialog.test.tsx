import { useMutation } from "@tanstack/react-query"
import { act, waitFor } from "@testing-library/react"
import { authKeys } from "@web/libs/auth"
import { closeDeleteDialog } from "@web/routes/_authenticated/app/pengaturan/_stores/delete-dialog-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { useDeleteDialog } from "../use-delete-dialog.ts"

setupApiServer()
beforeEach(() => mockSession(ONBOARDED_SESSION))
afterEach(closeDeleteDialog)

function useDialogWithDeletion() {
	const hanging = useMutation({
		mutationKey: authKeys.deleteBusiness,
		mutationFn: () => new Promise<void>(() => {}),
	})
	return { dialog: useDeleteDialog(), start: () => hanging.mutate() }
}

describe("useDeleteDialog", () => {
	it("menyebut nama usaha dan membuka serta menutup", async () => {
		const hook = await mountHook(useDeleteDialog, createTestQueryClient())
		await waitFor(() => expect(hook.value().title).toBe("Hapus Kopi Senja?"))
		expect(hook.value().isOpen).toBe(false)
		act(() => hook.value().open())
		expect(hook.value().isOpen).toBe(true)
		act(() => hook.value().setOpen(false))
		expect(hook.value().isOpen).toBe(false)
		act(() => hook.value().setOpen(true))
		expect(hook.value().isOpen).toBe(true)
	})

	it("tidak bisa ditutup selagi penghapusan berjalan", async () => {
		const hook = await mountHook(useDialogWithDeletion, createTestQueryClient())
		act(() => hook.value().dialog.open())
		act(() => hook.value().start())
		await waitFor(() => expect(hook.queryClient.isMutating()).toBe(1))
		act(() => hook.value().dialog.setOpen(false))
		expect(hook.value().dialog.isOpen).toBe(true)
	})
})

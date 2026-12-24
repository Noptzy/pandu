import { afterEach, describe, expect, it } from "vitest"
import { closeDeleteDialog, deleteDialogStore, openDeleteDialog } from "../delete-dialog-store.ts"

afterEach(closeDeleteDialog)

describe("deleteDialogStore", () => {
	it("tertutup sejak awal dan bisa dibuka lalu ditutup", () => {
		expect(deleteDialogStore.get().isOpen).toBe(false)
		openDeleteDialog()
		openDeleteDialog()
		expect(deleteDialogStore.get().isOpen).toBe(true)
		closeDeleteDialog()
		expect(deleteDialogStore.get().isOpen).toBe(false)
	})
})

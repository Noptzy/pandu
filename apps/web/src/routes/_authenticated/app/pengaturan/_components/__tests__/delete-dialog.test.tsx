import { screen, waitFor } from "@testing-library/react"
import {
	closeDeleteDialog,
	openDeleteDialog,
} from "@web/routes/_authenticated/app/pengaturan/_stores/delete-dialog-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { renderPart } from "@web/test-utils/render-part"
import { act } from "react"
import { afterEach, describe, expect, it } from "vitest"
import { DeleteDialog } from "../delete-dialog.tsx"

setupApiServer()
afterEach(closeDeleteDialog)

async function open() {
	const view = await renderPart(
		<>
			<p>siap</p>
			<DeleteDialog />
		</>,
		"siap",
		{ session: ONBOARDED_SESSION },
	)
	act(openDeleteDialog)
	const dialog = await screen.findByRole("dialog", { name: "Hapus Kopi Senja?" })
	return { ...view, dialog }
}

describe("DeleteDialog", () => {
	it("menyebut nama usaha dan menjelaskan akibatnya", async () => {
		const { dialog } = await open()
		expect(dialog).toHaveAccessibleDescription(
			"Semua menu, penjualan, bobot, dan daftar incaran ikut terhapus",
		)
		expect(screen.getByRole("textbox", { name: /Ketik Kopi Senja/ })).toHaveFocus()
	})

	it.each(["Tutup", "Batal"])("bisa dibatalkan lewat %s", async (name) => {
		const { user } = await open()
		await user.click(screen.getByRole("button", { name }))
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
	})

	it("menutup dengan Escape", async () => {
		const { user } = await open()
		await user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
	})
})

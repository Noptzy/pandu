import { screen } from "@testing-library/react"
import { DELETE_COPY } from "@web/routes/_authenticated/app/pengaturan/_constants/settings-copy.ts"
import {
	closeDeleteDialog,
	deleteDialogStore,
} from "@web/routes/_authenticated/app/pengaturan/_stores/delete-dialog-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { afterEach, describe, expect, it } from "vitest"
import { DeleteCard } from "../delete-card.tsx"

setupApiServer()
afterEach(closeDeleteDialog)

describe("DeleteCard", () => {
	it("menjelaskan apa yang ikut terhapus dan hanya membuka konfirmasi", async () => {
		const marker = DELETE_COPY.description
		const { user } = await renderPart(<DeleteCard />, marker)
		expect(screen.getByRole("heading", { name: "Hapus usaha" })).toBeVisible()
		await user.click(screen.getByRole("button", { name: "Hapus usaha" }))
		expect(deleteDialogStore.get().isOpen).toBe(true)
	})
})

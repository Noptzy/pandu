import { screen } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockFieldErrors } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { afterEach, describe, expect, it } from "vitest"
import { ProfileForm } from "../profile-form.tsx"

setupApiServer()
afterEach(clearToasts)

async function open() {
	const view = await renderPart(<ProfileForm business={SAVED_BUSINESS} />, "Simpan nama")
	return {
		...view,
		box: screen.getByRole("textbox", { name: "Nama usaha" }),
		save: screen.getByRole("button", { name: "Simpan nama" }),
	}
}

describe("ProfileForm", () => {
	it("terisi nama sekarang dan belum bisa disimpan", async () => {
		const { box, save } = await open()
		expect(box).toHaveValue("Kopi Senja")
		expect(save).toBeDisabled()
	})

	it("menunjuk nama yang terlalu pendek", async () => {
		const { user, box } = await open()
		await user.clear(box)
		await user.type(box, "K{Enter}")
		expect(await screen.findByText("Nama usaha minimal 2 huruf.")).toBeVisible()
		expect(box).toHaveFocus()
	})

	it("memakai kata nama usaha untuk galat 422 dari server", async () => {
		mockFieldErrors("put", "/api/business", 422, "VALIDATION_FAILED", [
			{ location: "body.name", code: "NAME_TOO_LONG" },
		])
		const { user, box, save } = await open()
		await user.type(box, " Baru")
		await user.click(save)
		expect(
			await screen.findByText("Nama usaha terlalu panjang, paling banyak 80 karakter."),
		).toBeVisible()
		expect(screen.queryByText("Rincian dari server.")).toBeNull()
	})
})

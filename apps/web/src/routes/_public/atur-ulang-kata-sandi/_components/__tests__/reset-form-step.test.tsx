import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import {
	openResetLink,
	resetPasswordReset,
} from "@web/routes/_public/atur-ulang-kata-sandi/_stores/reset-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { ResetFormStep } from "../reset-form-step.tsx"

setupApiServer()
beforeEach(() => openResetLink("token-rahasia"))
afterEach(() => {
	resetPasswordReset()
	clearToasts()
})

async function open() {
	renderInRouter(<ResetFormStep />, createTestQueryClient())
	const box = await screen.findByLabelText("Kata sandi baru")
	return { box, user: userEvent.setup() }
}

describe("ResetFormStep", () => {
	it("meminta kata sandi baru tanpa pernah menampilkan token", async () => {
		const { box } = await open()
		expect(screen.getByRole("heading", { name: "Atur ulang kata sandi" })).toBeVisible()
		expect(box).toHaveAttribute("type", "password")
		expect(box).toHaveAttribute("autocomplete", "new-password")
		expect(document.body.textContent).not.toContain("token-rahasia")
	})

	it("menunjuk kata sandi yang terlalu pendek", async () => {
		const { box, user } = await open()
		await user.type(box, "pendek{Enter}")
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeVisible()
		expect(box).toHaveFocus()
	})

	it("menyimpan yang diketik saat server gagal", async () => {
		mockServerError("post", "/api/auth/reset-password")
		const { box, user } = await open()
		await user.type(box, "kata-sandi-baru-panjang{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(box).toHaveValue("kata-sandi-baru-panjang")
	})
})

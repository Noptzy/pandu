import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { goToBusinessStep, MAP_MOCK } from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

async function openBusiness() {
	const user = userEvent.setup()
	renderAt("/daftar")
	await goToBusinessStep(user)
	return user
}

describe("useAgreeField", { timeout: 20_000 }, () => {
	it("mulai tanpa centang dan tanpa galat", async () => {
		await openBusiness()
		expect(screen.getByRole("checkbox", { name: /Aku setuju/ })).not.toBeChecked()
		expect(screen.queryByText("Centang persetujuan dulu untuk membuat akun")).toBeNull()
	})

	it("mencentang dan membatalkan centang", async () => {
		const user = await openBusiness()
		const box = screen.getByRole("checkbox", { name: /Aku setuju/ })
		await user.click(box)
		expect(box).toBeChecked()
		await user.click(box)
		expect(box).not.toBeChecked()
	})

	it("menampilkan galat saat dikirim tanpa centang lalu menghapusnya setelah dicentang", async () => {
		const user = await openBusiness()
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(await screen.findByText("Centang persetujuan dulu untuk membuat akun")).toBeVisible()
		await user.click(screen.getByRole("checkbox", { name: /Aku setuju/ }))
		await waitFor(() =>
			expect(screen.queryByText("Centang persetujuan dulu untuk membuat akun")).toBeNull(),
		)
	})

	it("bisa dicentang dengan keyboard", async () => {
		const user = await openBusiness()
		const box = screen.getByRole("checkbox", { name: /Aku setuju/ })
		box.focus()
		await user.keyboard(" ")
		expect(box).toBeChecked()
	})
})

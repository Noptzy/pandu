import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { goToBusinessStep, MAP_MOCK } from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

async function open() {
	const user = userEvent.setup()
	renderAt("/daftar")
	await goToBusinessStep(user)
	return user
}

describe("BusinessStep", { timeout: 20_000 }, () => {
	it("asks for the business name with its hint and has the create button", async () => {
		await open()
		expect(screen.getByRole("textbox", { name: "Nama usaha" })).toHaveAttribute(
			"placeholder",
			"Kopi Senja",
		)
		expect(
			screen.getByText("Langkah 2 dari 2. Boleh nama rencana kalau belum buka."),
		).toBeInTheDocument()
		expect(screen.getByRole("button", { name: "Buat akun" })).toBeInTheDocument()
	})

	it("needs both a name and the agreement before creating the account", async () => {
		const user = await open()
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(await screen.findByText("Tulis nama usahamu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Centang persetujuan dulu untuk membuat akun")).toBeInTheDocument()
		expect(screen.getByRole("textbox", { name: "Nama usaha" })).toHaveFocus()
	})

	it("rejects a one letter business name", async () => {
		const user = await open()
		await user.type(screen.getByRole("textbox", { name: "Nama usaha" }), "K")
		await user.click(screen.getByRole("checkbox", { name: /Aku setuju/ }))
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(await screen.findByText("Nama usaha minimal 2 huruf.")).toBeInTheDocument()
	})

	it("goes back to the account step on request", async () => {
		const user = await open()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		expect(await screen.findByRole("textbox", { name: "Nama kamu" })).toBeVisible()
	})
})

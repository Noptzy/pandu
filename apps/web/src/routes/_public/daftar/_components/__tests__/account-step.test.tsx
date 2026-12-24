import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import {
	fillAccount,
	MAP_MOCK,
	passwordBox,
} from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

async function open() {
	const user = userEvent.setup()
	const router = renderAt("/daftar")
	await screen.findByRole("textbox", { name: "Nama kamu" })
	return { user, router }
}

describe("AccountStep", { timeout: 20_000 }, () => {
	it("has name, email and a masked password with the right autofill hints", async () => {
		await open()
		expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveAttribute(
			"autocomplete",
			"name",
		)
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveAttribute("type", "email")
		expect(passwordBox()).toHaveAttribute("type", "password")
		expect(passwordBox()).toHaveAttribute("autocomplete", "new-password")
	})

	it("explains each empty field and focuses the first one on Lanjut", async () => {
		const { user } = await open()
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(await screen.findByText("Tulis namamu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Tulis emailmu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Tulis kata sandimu dulu.")).toBeInTheDocument()
		expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveFocus()
	})

	it("rejects an eleven character password but accepts twelve", async () => {
		const { user } = await open()
		await fillAccount(user, { name: "Rani", email: "rani@kopisenja.id", password: "12345678901" })
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
		await user.type(passwordBox(), "2")
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(await screen.findByRole("textbox", { name: "Nama usaha" })).toBeVisible()
	})

	it("links to the sign in page for people who already have an account", async () => {
		await open()
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
	})

	it("carries a safe redirect over to the sign in link", async () => {
		const user = userEvent.setup()
		renderAt("/daftar?redirect=%2Fapp%2Fproduksi")
		await screen.findByRole("textbox", { name: "Nama kamu" })
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute(
			"href",
			"/masuk?redirect=%2Fapp%2Fproduksi",
		)
		expect(user).toBeDefined()
	})
})

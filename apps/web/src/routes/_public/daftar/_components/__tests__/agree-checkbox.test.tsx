import { fireEvent, screen } from "@testing-library/react"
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

describe("AgreeCheckbox", { timeout: 20_000 }, () => {
	it("starts unchecked and links to how PANDU uses data in a new tab", async () => {
		await open()
		expect(screen.getByRole("checkbox", { name: /Aku setuju/ })).not.toBeChecked()
		const link = screen.getByRole("link", { name: "cara PANDU memakai data" })
		expect(link).toHaveAttribute("href", "/#data")
		expect(link).toHaveAttribute("target", "_blank")
		expect(link).toHaveAttribute("rel", "noreferrer")
	})

	it("toggles with the mouse and the space key", async () => {
		const user = await open()
		const box = screen.getByRole("checkbox", { name: /Aku setuju/ })
		await user.click(box)
		expect(box).toBeChecked()
		box.focus()
		await user.keyboard(" ")
		expect(box).not.toBeChecked()
	})

	it("clears its error once checked", async () => {
		const user = await open()
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(
			await screen.findByText("Centang persetujuan dulu untuk membuat akun"),
		).toBeInTheDocument()
		await user.click(screen.getByRole("checkbox", { name: /Aku setuju/ }))
		expect(screen.queryByText("Centang persetujuan dulu untuk membuat akun")).toBeNull()
	})

	it("does not tick the box when the pointer presses the link", async () => {
		await open()
		const link = screen.getByRole("link", { name: "cara PANDU memakai data" })
		for (const press of [
			fireEvent.pointerDown,
			fireEvent.mouseDown,
			fireEvent.pointerUp,
			fireEvent.mouseUp,
		])
			press(link)
		expect(screen.getByRole("checkbox", { name: /Aku setuju/ })).not.toBeChecked()
	})

	it("memberi kotak centang nama agreed supaya galat bisa memfokuskannya", async () => {
		await open()
		expect(screen.getByRole("checkbox", { name: /Aku setuju/ })).toHaveAttribute("name", "agreed")
	})

	it("memindahkan fokus ke kotak yang belum dicentang saat nama usaha sudah terisi", async () => {
		const user = await open()
		await user.type(screen.getByRole("textbox", { name: "Nama usaha" }), "Kopi Senja")
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		const box = screen.getByRole("checkbox", { name: /Aku setuju/ })
		await screen.findByText("Centang persetujuan dulu untuk membuat akun")
		expect(box).toHaveFocus()
	})

	it("menghubungkan galat ke kotak centang dan menandainya tidak valid", async () => {
		const user = await open()
		const box = screen.getByRole("checkbox", { name: /Aku setuju/ })
		expect(box).not.toHaveAttribute("aria-describedby")
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		const message = await screen.findByText("Centang persetujuan dulu untuk membuat akun")
		expect(box).toHaveAttribute("aria-describedby", message.id)
		expect(box).toHaveAccessibleDescription("Centang persetujuan dulu untuk membuat akun")
		expect(box.closest("label")).toHaveAttribute("data-invalid", "true")
	})

	it("memberi target sentuh setinggi 44 px", async () => {
		await open()
		expect(screen.getByRole("checkbox", { name: /Aku setuju/ }).closest("label")).toHaveClass(
			"pointer-coarse:min-h-11",
		)
	})
})

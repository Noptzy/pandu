import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("FieldPassword", () => {
	it("is masked, named after its field and asks the browser for a new password", () => {
		render(<FormHarness onSubmit={vi.fn()} />)
		const field = screen.getByLabelText("Kata sandi")
		expect(field).toHaveAttribute("type", "password")
		expect(field).toHaveAttribute("name", "password")
		expect(field).toHaveAttribute("autocomplete", "new-password")
	})

	it("shows the error only after the user leaves the field", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.type(screen.getByLabelText("Kata sandi"), "pendek")
		expect(screen.queryByText("Kata sandi minimal 12 karakter.")).toBeNull()
		await user.tab()
		await user.tab()
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
	})

	it("counts an emoji as one character when the schema counts code points", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByLabelText("Kata sandi"))
		await user.paste("😀".repeat(12))
		await user.tab()
		expect(screen.getByLabelText("Kata sandi")).toHaveValue("😀".repeat(12))
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { describe, expect, it, vi } from "vitest"
import { HIDE_PASSWORD_LABEL, PasswordInput, SHOW_PASSWORD_LABEL } from "../password-input.tsx"

function Controlled(props: { forceMask?: boolean }) {
	const [value, setValue] = useState("")
	return (
		<PasswordInput
			label="Kata sandi"
			value={value}
			onChange={setValue}
			forceMask={props.forceMask}
			autoComplete="new-password"
		/>
	)
}

describe("PasswordInput", () => {
	it("is masked by default and keeps the autocomplete hint for password managers", () => {
		render(<Controlled />)
		const field = screen.getByLabelText("Kata sandi")
		expect(field).toHaveAttribute("type", "password")
		expect(field).toHaveAttribute("autocomplete", "new-password")
	})

	it("reveals and hides only through the eye button inside the field", async () => {
		const user = userEvent.setup()
		render(<Controlled />)
		const field = screen.getByLabelText("Kata sandi")
		const toggle = screen.getByRole("button", { name: SHOW_PASSWORD_LABEL })
		expect(toggle).toHaveAttribute("aria-pressed", "false")
		expect(toggle.querySelector("[data-icon='eye']")).not.toBeNull()
		await user.click(toggle)
		expect(field).toHaveAttribute("type", "text")
		expect(screen.getByRole("button", { name: HIDE_PASSWORD_LABEL })).toHaveAttribute(
			"aria-pressed",
			"true",
		)
		expect(
			screen
				.getByRole("button", { name: HIDE_PASSWORD_LABEL })
				.querySelector("[data-icon='eye-off']"),
		).not.toBeNull()
		await user.click(screen.getByRole("button", { name: HIDE_PASSWORD_LABEL }))
		expect(field).toHaveAttribute("type", "password")
	})

	it("uses Indonesian wording for the toggle", () => {
		expect(SHOW_PASSWORD_LABEL).toBe("Tampilkan kata sandi")
		expect(HIDE_PASSWORD_LABEL).toBe("Sembunyikan kata sandi")
	})

	it("can be toggled with the keyboard", async () => {
		const user = userEvent.setup()
		render(<Controlled />)
		await user.tab()
		await user.tab()
		expect(screen.getByRole("button", { name: SHOW_PASSWORD_LABEL })).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(screen.getByLabelText("Kata sandi")).toHaveAttribute("type", "text")
	})

	it("masks again as soon as forceMask turns on", async () => {
		const user = userEvent.setup()
		const { rerender } = render(<PasswordInput label="Kata sandi" forceMask={false} />)
		await user.click(screen.getByRole("button", { name: SHOW_PASSWORD_LABEL }))
		expect(screen.getByLabelText("Kata sandi")).toHaveAttribute("type", "text")
		rerender(<PasswordInput label="Kata sandi" forceMask />)
		expect(screen.getByLabelText("Kata sandi")).toHaveAttribute("type", "password")
	})

	it("shows the error text, marks the field invalid and wires the description", () => {
		render(<PasswordInput label="Kata sandi" error="Kata sandi minimal 12 karakter." />)
		const field = screen.getByLabelText("Kata sandi")
		expect(field).toHaveAttribute("aria-invalid", "true")
		expect(screen.getByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
		expect(field).toHaveAccessibleDescription("Kata sandi minimal 12 karakter.")
		expect(field).toHaveClass("border-danger")
	})

	it("shows no error element when there is no error", () => {
		render(<PasswordInput label="Kata sandi" />)
		expect(screen.getByLabelText("Kata sandi")).not.toHaveAttribute("aria-invalid", "true")
		expect(screen.queryByText(/minimal/)).toBeNull()
	})

	it("renders the label action and the extra content in place", () => {
		render(
			<PasswordInput label="Kata sandi" labelAction={<a href="/lupa">Lupa kata sandi?</a>}>
				<p>Kekuatan</p>
			</PasswordInput>,
		)
		expect(screen.getByRole("link", { name: "Lupa kata sandi?" })).toBeInTheDocument()
		expect(screen.getByText("Kekuatan")).toBeInTheDocument()
	})

	it("types, reports changes and keeps a 128 character password and emoji intact", async () => {
		const onChange = vi.fn()
		const user = userEvent.setup()
		render(<PasswordInput label="Kata sandi" onChange={onChange} />)
		await user.click(screen.getByLabelText("Kata sandi"))
		await user.paste(`${"k".repeat(126)}😀😀`)
		expect(onChange).toHaveBeenLastCalledWith(`${"k".repeat(126)}😀😀`)
	})

	it("reserves room on the right so the eye never covers the text", () => {
		render(<PasswordInput label="Kata sandi" />)
		expect(screen.getByLabelText("Kata sandi")).toHaveClass("pr-[46px]")
	})
})

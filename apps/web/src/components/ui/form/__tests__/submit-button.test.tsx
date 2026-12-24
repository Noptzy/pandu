import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("SubmitButton", () => {
	it("renders a primary submit button with its label", () => {
		render(<FormHarness onSubmit={vi.fn()} />)
		const button = screen.getByRole("button", { name: "Kirim" })
		expect(button).toHaveAttribute("type", "submit")
		expect(button).toHaveClass("bg-accent")
	})

	it("shows a spinner and refuses presses while the form is submitting", async () => {
		let release: () => void = () => undefined
		const onSubmit = vi.fn(() => new Promise<void>((resolve) => (release = resolve)))
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.type(screen.getByLabelText("Kata sandi"), "kata-sandi-panjang")
		const button = screen.getByRole("button", { name: "Kirim" })
		expect(button.querySelector("span[aria-hidden='true']")).toBeNull()
		await user.click(button)
		expect(button).toHaveAttribute("data-pending", "true")
		expect(button.querySelector("span[aria-hidden='true']")).not.toBeNull()
		await user.click(button)
		expect(onSubmit).toHaveBeenCalledTimes(1)
		release()
	})

	it("can be drawn as a destructive action", () => {
		render(<FormHarness onSubmit={vi.fn()} submitVariant="danger" />)
		const button = screen.getByRole("button", { name: "Kirim" })
		expect(button).toHaveClass("bg-danger")
		expect(button).not.toHaveClass("bg-accent")
	})

	it("can be held back from outside while it waits for something else", () => {
		render(<FormHarness onSubmit={vi.fn()} holdSubmit />)
		expect(screen.getByRole("button", { name: "Kirim" })).toBeDisabled()
	})
})

import { fireEvent, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("FormRoot", () => {
	it("renders one form that does not use the browser validation bubbles", () => {
		const { container } = render(<FormHarness onSubmit={vi.fn()} />)
		const forms = container.querySelectorAll("form")
		expect(forms).toHaveLength(1)
		expect(forms[0]).toHaveAttribute("novalidate")
	})

	it("submits through TanStack Form on a button press and never reloads the page", async () => {
		const onSubmit = vi.fn()
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		const prevented: boolean[] = []
		const record = (event: Event) => prevented.push(event.defaultPrevented)
		document.addEventListener("submit", record)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.type(screen.getByLabelText("Kata sandi"), "kata-sandi-panjang")
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		document.removeEventListener("submit", record)
		expect(onSubmit).toHaveBeenCalledTimes(1)
		expect(prevented).toEqual([true])
	})

	it("ignores another Enter while the first submit is still running", async () => {
		const onSubmit = vi.fn(() => new Promise<void>(() => {}))
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.type(screen.getByLabelText("Kata sandi"), "kata-sandi-panjang{Enter}")
		fireEvent.submit(screen.getByRole("button", { name: /Kirim/ }).closest("form") as Element)
		fireEvent.submit(screen.getByRole("button", { name: /Kirim/ }).closest("form") as Element)
		expect(onSubmit).toHaveBeenCalledTimes(1)
	})

	it("does not call the submit handler for invalid values", async () => {
		const onSubmit = vi.fn()
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		await screen.findByText("Tulis emailmu dulu.")
		expect(onSubmit).not.toHaveBeenCalled()
	})
})

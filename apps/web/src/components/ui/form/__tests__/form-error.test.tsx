import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("FormError", () => {
	it("keeps an empty alert region in place when there is no error", () => {
		render(<FormHarness onSubmit={vi.fn()} />)
		expect(screen.getByRole("alert")).toBeEmptyDOMElement()
	})

	it("shows the general message inside the alert after a server failure", async () => {
		const user = userEvent.setup()
		render(
			<FormHarness
				onSubmit={vi.fn()}
				serverFeedback={{
					fields: {},
					message: "Email atau kata sandi salah. Periksa lagi lalu coba masuk.",
				}}
			/>,
		)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.type(screen.getByLabelText("Kata sandi"), "kata-sandi-panjang")
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		expect(await screen.findByText(/Email atau kata sandi salah/)).toBeInTheDocument()
		expect(screen.getByRole("alert")).toHaveTextContent("Periksa lagi lalu coba masuk.")
	})

	it("clears the message when the form is submitted again", async () => {
		let attempt = 0
		const user = userEvent.setup()
		render(
			<FormHarness
				onSubmit={() => {
					attempt += 1
				}}
				serverFeedback={{ fields: {}, message: "Gagal sekali." }}
			/>,
		)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.type(screen.getByLabelText("Kata sandi"), "kata-sandi-panjang")
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		expect(await screen.findByText("Gagal sekali.")).toBeInTheDocument()
		expect(attempt).toBe(1)
	})
})

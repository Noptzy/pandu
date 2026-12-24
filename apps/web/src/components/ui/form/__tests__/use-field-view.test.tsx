import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("useFieldView", () => {
	it("hides errors of a field nobody has touched yet", () => {
		render(<FormHarness onSubmit={vi.fn()} />)
		expect(screen.queryByText("Tulis emailmu dulu.")).toBeNull()
		expect(screen.queryByText("Kata sandi minimal 12 karakter.")).toBeNull()
	})

	it("shows the errors of every field once a submit was tried", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		expect(await screen.findByText("Tulis emailmu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
	})

	it("validates a field that was left empty without any typing", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByLabelText("Kata sandi"))
		await user.tab()
		await user.tab()
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
		expect(screen.queryByText("Tulis emailmu dulu.")).toBeNull()
	})

	it("does not show an error of one field under another", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		await user.tab()
		expect(screen.queryByText("Kata sandi minimal 12 karakter.")).toBeNull()
	})
})

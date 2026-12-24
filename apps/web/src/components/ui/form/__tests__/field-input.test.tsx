import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

describe("FieldInput", () => {
	it("is labelled, named after its field and starts empty", () => {
		render(<FormHarness onSubmit={vi.fn()} />)
		const field = screen.getByRole("textbox", { name: "Email" })
		expect(field).toHaveAttribute("name", "email")
		expect(field).toHaveAttribute("autocomplete", "email")
		expect(field).toHaveValue("")
	})

	it("follows what the user types", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.type(screen.getByRole("textbox", { name: "Email" }), "rani@kopisenja.id")
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveValue("rani@kopisenja.id")
	})

	it("keeps quiet about an empty field until the user leaves it", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByRole("textbox", { name: "Email" }))
		expect(screen.queryByText("Tulis emailmu dulu.")).toBeNull()
		await user.tab()
		expect(await screen.findByText("Tulis emailmu dulu.")).toBeInTheDocument()
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveAttribute("aria-invalid", "true")
	})

	it("takes the error away once the value is fixed", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByRole("textbox", { name: "Email" }))
		await user.tab()
		await screen.findByText("Tulis emailmu dulu.")
		await user.type(screen.getByRole("textbox", { name: "Email" }), "a")
		expect(screen.queryByText("Tulis emailmu dulu.")).toBeNull()
	})

	it("accepts a 10000 character paste without breaking the layout class", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.click(screen.getByRole("textbox", { name: "Email" }))
		await user.paste("a".repeat(10_000))
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveClass("w-full")
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveValue("a".repeat(10_000))
	})
})

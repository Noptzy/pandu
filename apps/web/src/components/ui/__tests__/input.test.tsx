import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { describe, expect, it, vi } from "vitest"
import { Input } from "../input.tsx"

function Controlled(): ReturnType<typeof Input> {
	const [value, setValue] = useState("")
	return <Input label="Nama usaha" value={value} onChange={setValue} />
}

describe("Input", () => {
	it("connects the visible label to the field", () => {
		render(<Input label="Nama usaha" />)
		const field = screen.getByRole("textbox", { name: "Nama usaha" })
		expect(field).toHaveClass("h-[42px]", "w-full", "rounded-md", "border-border-strong")
		expect(screen.getByText("Nama usaha")).toHaveClass("text-[14px]", "font-semibold")
	})

	it("hides the label visually but keeps it for screen readers", () => {
		render(<Input label="Cari menu" hideLabel />)
		expect(screen.getByText("Cari menu")).toHaveClass("sr-only")
		expect(screen.getByRole("textbox", { name: "Cari menu" })).toBeInTheDocument()
	})

	it("types into the field and reports the text", async () => {
		const onChange = vi.fn()
		const user = userEvent.setup()
		render(<Input label="Nama usaha" onChange={onChange} />)
		await user.type(screen.getByRole("textbox"), "Kopi")
		expect(onChange).toHaveBeenLastCalledWith("Kopi")
	})

	it("works as a controlled field", async () => {
		const user = userEvent.setup()
		render(<Controlled />)
		await user.type(screen.getByRole("textbox"), "Warung")
		expect(screen.getByRole("textbox")).toHaveValue("Warung")
	})

	it("shows the placeholder", () => {
		render(<Input label="Cari" placeholder="Cari kecamatan" />)
		expect(screen.getByPlaceholderText("Cari kecamatan")).toHaveClass("placeholder:text-text-faint")
	})

	it("describes the field with the hint", () => {
		render(<Input label="Nama usaha" hint="Boleh diganti nanti" />)
		const hint = screen.getByText("Boleh diganti nanti")
		expect(hint).toHaveClass("text-[13px]", "text-text-faint")
		expect(screen.getByRole("textbox")).toHaveAccessibleDescription("Boleh diganti nanti")
	})

	it("shows no error and stays valid without an error message", () => {
		render(<Input label="Nama usaha" />)
		const field = screen.getByRole("textbox")
		expect(field).not.toHaveAttribute("aria-invalid", "true")
		expect(field).toHaveClass("border-border-strong")
		expect(field).not.toHaveClass("border-danger")
	})

	it("flags the field invalid and shows the error message", () => {
		render(<Input label="Nama usaha" error="Tulis nama usaha, minimal 2 huruf" />)
		const field = screen.getByRole("textbox")
		expect(field).toHaveAttribute("aria-invalid", "true")
		expect(field).toHaveClass("border-danger")
		expect(field).not.toHaveClass("border-border-strong")
		const message = screen.getByText("Tulis nama usaha, minimal 2 huruf")
		expect(message).toHaveClass("text-[13px]", "text-danger")
		expect(field).toHaveAccessibleDescription("Tulis nama usaha, minimal 2 huruf")
	})

	it("replaces the hint with the error in the description", () => {
		render(<Input label="Nama usaha" hint="Boleh diganti nanti" error="Wajib diisi" />)
		expect(screen.getByRole("textbox")).toHaveAccessibleDescription("Wajib diisi")
	})

	it("clears the invalid state when the error goes away", () => {
		const { rerender } = render(<Input label="Nama usaha" error="Wajib diisi" />)
		rerender(<Input label="Nama usaha" />)
		expect(screen.getByRole("textbox")).not.toHaveAttribute("aria-invalid", "true")
		expect(screen.queryByText("Wajib diisi")).not.toBeInTheDocument()
	})

	it("treats an empty error string as no error", () => {
		render(<Input label="Nama usaha" error="" />)
		expect(screen.getByRole("textbox")).not.toHaveAttribute("aria-invalid", "true")
	})

	it("draws a leading icon and leaves room for it", () => {
		const { container } = render(<Input label="Cari" icon="search" />)
		expect(container.querySelector("svg")).toHaveAttribute("data-icon", "search")
		expect(container.querySelector("svg")).toHaveClass("absolute", "left-3", "text-text-faint")
		expect(screen.getByRole("textbox")).toHaveClass("pl-9")
	})

	it("has no icon and no extra left padding by default", () => {
		const { container } = render(<Input label="Nama usaha" />)
		expect(container.querySelector("svg")).toBeNull()
		expect(screen.getByRole("textbox")).not.toHaveClass("pl-9")
	})

	it("is a search field when asked", () => {
		render(<Input label="Cari" type="search" />)
		expect(screen.getByRole("searchbox", { name: "Cari" })).toBeInTheDocument()
	})

	it("marks focus and hover on the field", async () => {
		const user = userEvent.setup()
		render(<Input label="Nama usaha" />)
		const field = screen.getByRole("textbox")
		expect(field).toHaveClass("data-[focused]:border-accent")
		await user.hover(field)
		expect(field).toHaveAttribute("data-hovered", "true")
		await user.tab()
		expect(field).toHaveFocus()
		expect(field).toHaveAttribute("data-focused", "true")
	})

	it("is disabled and ignores typing", async () => {
		const onChange = vi.fn()
		const user = userEvent.setup()
		render(<Input label="Nama usaha" isDisabled onChange={onChange} />)
		const field = screen.getByRole("textbox")
		expect(field).toBeDisabled()
		expect(field).toHaveClass("disabled:opacity-45")
		await user.type(field, "abc")
		expect(onChange).not.toHaveBeenCalled()
	})

	it("is marked required for assistive technology", () => {
		render(<Input label="Nama usaha" isRequired />)
		expect(screen.getByRole("textbox")).toBeRequired()
	})

	it("merges a caller class onto the field wrapper", () => {
		const { container } = render(<Input label="Cari" className="max-w-80" />)
		expect(container.firstElementChild).toHaveClass("grid", "gap-[7px]", "max-w-80")
	})
})

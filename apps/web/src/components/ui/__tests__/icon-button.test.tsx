import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { IconButton } from "../icon-button.tsx"

describe("IconButton", () => {
	it("is named by its aria-label and draws the chosen icon", () => {
		const { container } = render(<IconButton icon="bell" aria-label="Notifikasi" />)
		expect(screen.getByRole("button", { name: "Notifikasi" })).toHaveAttribute("type", "button")
		expect(container.querySelector("svg")).toHaveAttribute("data-icon", "bell")
	})

	it("is a 36 pixel borderless square by default", () => {
		render(<IconButton icon="bell" aria-label="Notifikasi" />)
		expect(screen.getByRole("button")).toHaveClass(
			"size-9",
			"rounded-md",
			"border-transparent",
			"bg-transparent",
			"text-text-muted",
			"hover:bg-surface-2",
			"hover:text-text",
		)
	})

	it("draws a border and a surface background when bordered", () => {
		render(<IconButton icon="sliders" aria-label="Lapisan" bordered />)
		const button = screen.getByRole("button")
		expect(button).toHaveClass("border-border-strong", "bg-surface")
		expect(button).not.toHaveClass("border-transparent")
	})

	it("shows its name as a tip only when asked", () => {
		const { rerender } = render(<IconButton icon="edit" aria-label="Chat baru" />)
		expect(screen.getByRole("button")).not.toHaveAttribute("data-tip")
		rerender(<IconButton icon="edit" aria-label="Chat baru" tip="Chat baru" />)
		expect(screen.getByRole("button")).toHaveAttribute("data-tip", "Chat baru")
	})

	it("calls onPress on click and from the keyboard", async () => {
		const onPress = vi.fn()
		const user = userEvent.setup()
		render(<IconButton icon="plus" aria-label="Tambah" onPress={onPress} />)
		await user.click(screen.getByRole("button"))
		await user.keyboard("{Enter}")
		await user.keyboard(" ")
		expect(onPress).toHaveBeenCalledTimes(3)
	})

	it("ignores presses when disabled", async () => {
		const onPress = vi.fn()
		const user = userEvent.setup()
		render(<IconButton icon="plus" aria-label="Tambah" onPress={onPress} isDisabled />)
		const button = screen.getByRole("button", { name: "Tambah" })
		expect(button).toBeDisabled()
		expect(button).toHaveClass("disabled:opacity-45", "disabled:cursor-default")
		await user.click(button)
		expect(onPress).not.toHaveBeenCalled()
	})

	it("marks keyboard focus and hover", async () => {
		const user = userEvent.setup()
		render(<IconButton icon="plus" aria-label="Tambah" />)
		const button = screen.getByRole("button")
		await user.tab()
		expect(button).toHaveAttribute("data-focus-visible", "true")
		await user.hover(button)
		expect(button).toHaveAttribute("data-hovered", "true")
	})

	it("keeps a caller class", () => {
		render(<IconButton icon="plus" aria-label="Tambah" className="ml-auto" />)
		expect(screen.getByRole("button")).toHaveClass("ml-auto", "size-9")
	})
})

import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { Button, buttonStyles } from "../button.tsx"

describe("Button", () => {
	it("renders its label as a button that does not submit forms", () => {
		render(<Button>Simpan</Button>)
		const button = screen.getByRole("button", { name: "Simpan" })
		expect(button).toHaveAttribute("type", "button")
	})

	it("uses the neutral variant at medium size by default", () => {
		render(<Button>Simpan</Button>)
		expect(screen.getByRole("button")).toHaveClass(
			"h-10",
			"px-4",
			"rounded-md",
			"text-[14px]",
			"bg-surface",
			"border-border-strong",
			"font-semibold",
		)
	})

	it("colors the primary variant with the accent", () => {
		render(<Button variant="primary">Simpan</Button>)
		expect(screen.getByRole("button")).toHaveClass(
			"bg-accent",
			"border-accent",
			"text-accent-fg",
			"hover:bg-accent-hover",
			"hover:border-accent-hover",
		)
	})

	it("colors the danger variant with the danger token and a darker hover", () => {
		render(<Button variant="danger">Hapus</Button>)
		const button = screen.getByRole("button")
		expect(button).toHaveClass("bg-danger", "border-danger")
		expect(button.className).toContain("color-mix(in_srgb,var(--danger)_88%,#000)")
		expect(button.className).toContain("dark:text-[#2a0c0a]")
	})

	it("removes background and border from the ghost variant", () => {
		render(<Button variant="ghost">Batal</Button>)
		expect(screen.getByRole("button")).toHaveClass(
			"bg-transparent",
			"border-transparent",
			"text-text-muted",
			"hover:bg-surface-2",
			"hover:text-text",
		)
	})

	it("sizes the small and large buttons from the design", () => {
		const { rerender } = render(<Button size="sm">Kecil</Button>)
		expect(screen.getByRole("button")).toHaveClass("h-8", "px-3", "text-[13px]", "rounded-sm")
		rerender(<Button size="lg">Besar</Button>)
		expect(screen.getByRole("button")).toHaveClass(
			"h-12",
			"px-[22px]",
			"rounded-[12px]",
			"text-[15px]",
			"font-semibold",
		)
	})

	it("shrinks slightly when pressed and fades when disabled", () => {
		render(<Button>Simpan</Button>)
		expect(screen.getByRole("button")).toHaveClass(
			"active:scale-[.97]",
			"disabled:opacity-45",
			"disabled:cursor-default",
		)
	})

	it("puts the icon before the label and the trailing icon after it", () => {
		render(
			<Button icon="plus" trailingIcon="arrow">
				Tambah
			</Button>,
		)
		const button = screen.getByRole("button", { name: "Tambah" })
		const children = Array.from(button.childNodes)
		expect(children).toHaveLength(3)
		expect((children[0] as Element).getAttribute("data-icon")).toBe("plus")
		expect(children[1]?.textContent).toBe("Tambah")
		expect((children[2] as Element).getAttribute("data-icon")).toBe("arrow")
	})

	it("renders no icon when none is given", () => {
		const { container } = render(<Button>Simpan</Button>)
		expect(container.querySelector("svg")).toBeNull()
	})

	it("calls onPress on click", async () => {
		const onPress = vi.fn()
		render(<Button onPress={onPress}>Simpan</Button>)
		await userEvent.setup().click(screen.getByRole("button"))
		expect(onPress).toHaveBeenCalledTimes(1)
	})

	it("calls onPress from the keyboard with Enter and Space", async () => {
		const onPress = vi.fn()
		const user = userEvent.setup()
		render(<Button onPress={onPress}>Simpan</Button>)
		await user.tab()
		await user.keyboard("{Enter}")
		await user.keyboard(" ")
		expect(onPress).toHaveBeenCalledTimes(2)
	})

	it("ignores clicks and keys and leaves the tab order when disabled", async () => {
		const onPress = vi.fn()
		const user = userEvent.setup()
		render(
			<Button isDisabled onPress={onPress}>
				Simpan
			</Button>,
		)
		const button = screen.getByRole("button", { name: "Simpan" })
		expect(button).toBeDisabled()
		await user.click(button)
		await user.tab()
		await user.keyboard("{Enter}")
		expect(onPress).not.toHaveBeenCalled()
		expect(button).not.toHaveFocus()
	})

	it("marks keyboard focus so the focus ring can show", async () => {
		const user = userEvent.setup()
		render(<Button>Simpan</Button>)
		await user.tab()
		const button = screen.getByRole("button")
		expect(button).toHaveFocus()
		expect(button).toHaveAttribute("data-focus-visible", "true")
	})

	it("marks hover so the hover style can show", async () => {
		const user = userEvent.setup()
		render(<Button>Simpan</Button>)
		const button = screen.getByRole("button")
		await user.hover(button)
		expect(button).toHaveAttribute("data-hovered", "true")
		await user.unhover(button)
		expect(button).not.toHaveAttribute("data-hovered")
	})

	it("lets a caller class win over the built in utility", () => {
		render(<Button className="w-full h-10">Simpan</Button>)
		const button = screen.getByRole("button")
		expect(button).toHaveClass("w-full", "h-10")
		expect(button).not.toHaveClass("h-9")
	})

	it("forwards a submit type and an accessible name for assistive technology", () => {
		render(
			<Button type="submit" aria-label="Kirim formulir">
				Kirim
			</Button>,
		)
		const button = screen.getByRole("button", { name: "Kirim formulir" })
		expect(button).toHaveAttribute("type", "submit")
	})
})

describe("buttonStyles", () => {
	it("dipakai ulang untuk tautan yang harus tampil seperti tombol", () => {
		expect(buttonStyles({ variant: "primary" })).toContain("bg-accent")
		expect(buttonStyles()).toContain("bg-surface")
		expect(buttonStyles({ variant: "ghost", size: "sm" })).toContain("h-8")
	})
})

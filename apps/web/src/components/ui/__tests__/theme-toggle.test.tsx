import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { ThemeToggle } from "../theme-toggle.tsx"

const root = document.documentElement

describe("ThemeToggle", () => {
	beforeEach(() => {
		localStorage.clear()
		root.classList.remove("dark")
		root.removeAttribute("data-theme")
	})

	afterEach(() => {
		vi.restoreAllMocks()
	})

	it("offers dark mode with a moon icon while light is showing", () => {
		const { container } = render(<ThemeToggle />)
		expect(screen.getByRole("button", { name: "Ganti ke mode gelap" })).toBeInTheDocument()
		expect(container.querySelector("circle")).toBeNull()
		expect(container.querySelector("path")).toHaveAttribute(
			"d",
			expect.stringMatching(/^M20 14\.5/),
		)
	})

	it("offers light mode with a sun icon while dark is showing", () => {
		root.classList.add("dark")
		const { container } = render(<ThemeToggle />)
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeInTheDocument()
		expect(container.querySelector("circle")).not.toBeNull()
	})

	it("hides the decorative icon from assistive technology", () => {
		const { container } = render(<ThemeToggle />)
		expect(container.querySelector("svg")).toHaveAttribute("aria-hidden", "true")
	})

	it("switches theme with a single click and remembers it", async () => {
		const user = userEvent.setup()
		render(<ThemeToggle />)
		await user.click(screen.getByRole("button", { name: "Ganti ke mode gelap" }))
		expect(root.classList.contains("dark")).toBe(true)
		expect(localStorage.getItem("pandu-tema")).toBe("gelap")
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeInTheDocument()
	})

	it("switches back to light on the second click", async () => {
		const user = userEvent.setup()
		render(<ThemeToggle />)
		await user.click(screen.getByRole("button"))
		await user.click(screen.getByRole("button"))
		expect(root.classList.contains("dark")).toBe(false)
		expect(localStorage.getItem("pandu-tema")).toBe("terang")
		expect(screen.getByRole("button", { name: "Ganti ke mode gelap" })).toBeInTheDocument()
	})

	it("can be reached and pressed with the keyboard", async () => {
		const user = userEvent.setup()
		render(<ThemeToggle />)
		await user.tab()
		expect(screen.getByRole("button")).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(root.classList.contains("dark")).toBe(true)
		await user.keyboard(" ")
		expect(root.classList.contains("dark")).toBe(false)
	})

	it("keeps working when storage is blocked", async () => {
		vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
			throw new Error("blocked")
		})
		const user = userEvent.setup()
		render(<ThemeToggle />)
		await user.click(screen.getByRole("button"))
		expect(root.classList.contains("dark")).toBe(true)
	})

	it("accepts extra classes that win over its own size", () => {
		render(<ThemeToggle className="size-10 rounded-[14px]" />)
		const button = screen.getByRole("button")
		expect(button).toHaveClass("size-10", "rounded-[14px]")
		expect(button).not.toHaveClass("size-[34px]", "rounded-[10px]")
	})

	it("keeps two toggles on the page in step", async () => {
		const user = userEvent.setup()
		render(
			<>
				<ThemeToggle />
				<ThemeToggle />
			</>,
		)
		const [first] = screen.getAllByRole("button")
		if (!first) throw new Error("missing toggle")
		await user.click(first)
		for (const button of screen.getAllByRole("button")) {
			expect(button).toHaveAccessibleName("Ganti ke mode terang")
		}
	})
})

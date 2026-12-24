import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { PendingPage } from "../pending-page.tsx"

describe("PendingPage", () => {
	it("says in plain words that the page is being prepared, as a status", () => {
		render(<PendingPage />)
		expect(screen.getByRole("status")).toHaveTextContent("Sebentar, halamannya sedang disiapkan…")
	})

	it("fills the screen with the theme tokens, not fixed colours", () => {
		const { container } = render(<PendingPage />)
		const main = container.querySelector("main")
		expect(main).toHaveClass("min-h-dvh", "bg-background", "text-text-muted")
		expect(container.innerHTML).not.toMatch(/#[0-9a-f]{3,6}/i)
	})

	it("hides the spinner from screen readers", () => {
		const { container } = render(<PendingPage />)
		expect(container.querySelector("[aria-hidden='true']")).not.toBeNull()
	})
})

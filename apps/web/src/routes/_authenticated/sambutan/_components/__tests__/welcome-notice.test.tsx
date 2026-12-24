import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { WelcomeNotice } from "../welcome-notice.tsx"

describe("WelcomeNotice", () => {
	it("is an empty alert region without a message", () => {
		render(<WelcomeNotice message={null} />)
		expect(screen.getByRole("alert")).toBeEmptyDOMElement()
	})

	it("shows the message", () => {
		render(<WelcomeNotice message="Layanan sedang bermasalah, coba lagi sebentar." />)
		expect(screen.getByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
	})

	it("wraps a long message instead of overflowing", () => {
		render(<WelcomeNotice message={"Panjang ".repeat(60)} />)
		expect(screen.getByRole("alert").firstElementChild).toHaveClass("[overflow-wrap:anywhere]")
	})
})

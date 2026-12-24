import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ChatGreeting } from "../chat-greeting.tsx"

describe("ChatGreeting", () => {
	it("menyapa dengan judul yang bisa patah dan wajah hiasan yang disembunyikan", () => {
		const title = `Mau cek apa hari ini, ${"Raden".repeat(20)}?`
		const { container } = render(<ChatGreeting variant="page" title={title} body="Tanya saja." />)
		expect(screen.getByRole("heading", { level: 2, name: title })).toHaveClass(
			"[overflow-wrap:anywhere]",
		)
		expect(container.querySelector("[aria-hidden='true']")).toHaveClass("block")
	})
})

import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Brand } from "../brand.tsx"

describe("Brand", () => {
	it("menulis nama dan menyiapkan logo terang serta gelap tanpa mengulang nama", () => {
		const { container } = render(<Brand width={40} />)
		expect(screen.getByText("PANDU")).toBeVisible()
		const logos = [...container.querySelectorAll("img")]
		expect(logos.map((logo) => logo.alt)).toEqual(["", ""])
		expect(logos[0]).toHaveClass("dark:hidden")
		expect(logos[1]).toHaveClass("hidden", "dark:block")
		expect(logos[0]).toHaveAttribute("height", "30")
	})
})

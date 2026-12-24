import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { BrandMark } from "../brand-mark.tsx"

describe("BrandMark", () => {
	it("menulis nama dan memakai satu logo untuk tiap tema", () => {
		const { container } = render(<BrandMark />)

		expect(screen.getByText("PANDU")).toBeVisible()
		expect([...container.querySelectorAll("img")].map((img) => img.getAttribute("src"))).toEqual([
			"/logo-mark.png",
			"/logo-mark-gelap.png",
		])
	})

	it("tidak membacakan logo dua kali kepada pembaca layar", () => {
		const { container } = render(<BrandMark />)

		for (const img of container.querySelectorAll("img")) expect(img).toHaveAttribute("alt", "")
	})
})

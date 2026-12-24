import { render, screen, within } from "@testing-library/react"
import { afterEach, describe, expect, it } from "vitest"
import { LandingFooter } from "../landing-footer.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

describe.each(["light", "dark"])("LandingFooter in %s mode", (mode) => {
	it("renders the contentinfo landmark with the project line", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		render(<LandingFooter />)
		const footer = screen.getByRole("contentinfo")
		expect(footer).toHaveTextContent(
			"Platform Analisis Navigasi Dukungan Keputusan UMKM, Kota Bandung 2026",
		)
	})
})

describe("LandingFooter", () => {
	it("keeps the attribution sentence word for word", () => {
		render(<LandingFooter />)
		const credits = within(screen.getByRole("contentinfo")).getByText(/Data peta/)
		expect(credits.closest("p")?.textContent).toBe(
			"Data peta © kontributor OpenStreetMap (ODbL), Overture Maps Foundation (CDLA-Permissive-2.0). Peta dasar dari OpenFreeMap.",
		)
	})

	it("links OpenStreetMap, Overture Maps Foundation and OpenFreeMap", () => {
		render(<LandingFooter />)
		expect(screen.getByRole("link", { name: "OpenStreetMap" })).toHaveAttribute(
			"href",
			"https://www.openstreetmap.org/copyright",
		)
		expect(screen.getByRole("link", { name: "Overture Maps Foundation" })).toHaveAttribute(
			"href",
			"https://overturemaps.org",
		)
		expect(screen.getByRole("link", { name: "OpenFreeMap" })).toHaveAttribute(
			"href",
			"https://openfreemap.org",
		)
	})

	it("shows exactly three links and nothing else clickable", () => {
		render(<LandingFooter />)
		expect(screen.getAllByRole("link")).toHaveLength(3)
		expect(screen.queryByRole("button")).not.toBeInTheDocument()
	})

	it("underlines the credit links so they read as links", () => {
		render(<LandingFooter />)
		for (const link of screen.getAllByRole("link")) {
			expect(link).toHaveClass("underline")
		}
	})
})

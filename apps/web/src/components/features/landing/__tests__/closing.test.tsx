import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { Closing } from "../closing.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

const TITLE = "Sudah naksir tiga lokasi? Bandingkan dulu sebelum tanda tangan sewa"

describe.each(["light", "dark"])("Closing in %s mode", (mode) => {
	it("renders the closing title with both calls to action", async () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		renderInRouter(<Closing />)
		expect(await screen.findByRole("heading", { level: 2, name: TITLE })).toBeInTheDocument()
		expect(screen.getAllByRole("link")).toHaveLength(2)
	})
})

describe("Closing", () => {
	it("links to the map and to registration", async () => {
		renderInRouter(<Closing />)
		expect(await screen.findByRole("link", { name: "Bandingkan kecamatan" })).toHaveAttribute(
			"href",
			"/peta",
		)
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
	})

	it("sits in a section labelled by its title on the plum panel", async () => {
		renderInRouter(<Closing />)
		const section = await screen.findByRole("region", { name: TITLE })
		expect(section.firstElementChild).toHaveClass("plum", "bg-background")
	})
})

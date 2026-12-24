import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { ButtonLink } from "../button-link.tsx"

describe("ButtonLink", () => {
	it("menjadi tautan bergaya tombol dengan ikon", async () => {
		renderInRouter(
			<ButtonLink to="/peta" variant="primary" size="lg" icon="map">
				Buka peta
			</ButtonLink>,
		)
		const link = await screen.findByRole("link", { name: "Buka peta" })
		expect(link).toHaveAttribute("href", "/peta")
		expect(link).toHaveClass("bg-accent", "h-12")
		expect(link.querySelector("svg[data-icon='map']")).not.toBeNull()
	})
})

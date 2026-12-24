import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { TextLink } from "../text-link.tsx"

describe("TextLink", () => {
	it("menuju rute dengan gaya tautan", async () => {
		renderInRouter(
			<TextLink to="/masuk" className="text-[13px]">
				Masuk
			</TextLink>,
		)
		const link = await screen.findByRole("link", { name: "Masuk" })
		expect(link).toHaveAttribute("href", "/masuk")
		expect(link).toHaveClass("underline", "text-[13px]")
	})
})

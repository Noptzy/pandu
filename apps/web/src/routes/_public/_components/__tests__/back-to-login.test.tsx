import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { BackToLogin } from "../back-to-login.tsx"

describe("BackToLogin", () => {
	it("menautkan kembali ke halaman masuk", async () => {
		renderInRouter(<BackToLogin />)
		expect(await screen.findByRole("link", { name: "Kembali ke halaman masuk" })).toHaveAttribute(
			"href",
			"/masuk",
		)
	})
})

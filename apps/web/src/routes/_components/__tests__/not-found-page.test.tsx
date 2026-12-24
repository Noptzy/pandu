import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app"
import { describe, expect, it } from "vitest"
import { NotFoundPage } from "../not-found-page"

describe("NotFoundPage", () => {
	it("menjelaskan masalahnya dengan bahasa biasa", async () => {
		renderInRouter(<NotFoundPage />)

		expect(
			await screen.findByRole("heading", { level: 1, name: "Halaman ini tidak ditemukan" }),
		).toBeInTheDocument()
		expect(screen.queryByText(/404/)).not.toBeInTheDocument()
	})

	it("menyediakan jalan kembali ke beranda", async () => {
		renderInRouter(<NotFoundPage />)

		expect(await screen.findByRole("link", { name: "Kembali ke beranda" })).toHaveAttribute(
			"href",
			"/",
		)
	})
})

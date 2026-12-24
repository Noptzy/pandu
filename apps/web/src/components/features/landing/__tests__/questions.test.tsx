import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { DATA_SOURCES, FAQ_ITEMS } from "../faq-items.ts"
import { Questions } from "../questions.tsx"

describe("Questions", () => {
	it("membuka pertanyaan pertama dan bisa membuka yang lain", async () => {
		const user = userEvent.setup()
		renderInRouter(<Questions />)
		const [first, second] = await screen.findAllByRole("button")
		expect(first).toHaveAttribute("aria-expanded", "true")
		expect(second).toHaveAttribute("aria-expanded", "false")
		await user.click(second as HTMLElement)
		expect(second).toHaveAttribute("aria-expanded", "true")
		expect(screen.getByText(FAQ_ITEMS[1]?.answer ?? "")).toBeVisible()
	})

	it("menyebut semua sumber data", async () => {
		renderInRouter(<Questions />)
		await screen.findAllByRole("button")
		expect(screen.getAllByRole("term")).toHaveLength(DATA_SOURCES.length)
	})
})

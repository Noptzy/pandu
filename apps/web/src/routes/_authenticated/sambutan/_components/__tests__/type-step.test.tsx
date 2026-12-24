import { screen } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { TypeStep } from "../type-step.tsx"

setupApiServer()
beforeEach(resetWelcome)
const TITLE = "Usaha F&B apa yang kamu jalankan?"

describe("TypeStep", { timeout: 20_000 }, () => {
	it("offers the six kinds of business", async () => {
		await renderPart(<TypeStep />, TITLE)
		expect(
			screen.getAllByRole("radio").map((radio) => radio.closest("label")?.textContent),
		).toEqual([
			"Kedai kopi",
			"Warung makan",
			"Minuman kekinian",
			"Roti dan kue",
			"Camilan",
			"Dapur online",
		])
	})

	it("records the choice and explains which profile the score uses", async () => {
		const { user } = await renderPart(<TypeStep />, TITLE)
		await user.click(screen.getByRole("radio", { name: "Warung makan" }))
		expect(welcomeStore.get().fnbType).toBe("makan")
		expect(screen.getByText(/profil warung makan/)).toBeInTheDocument()
	})

	it("uses the coffee profile for a drink business", async () => {
		const { user } = await renderPart(<TypeStep />, TITLE)
		await user.click(screen.getByRole("radio", { name: "Minuman kekinian" }))
		expect(screen.getByText(/profil kedai kopi/)).toBeInTheDocument()
	})

	it("shows the inline error", async () => {
		await renderPart(<TypeStep />, TITLE)
		act(() =>
			welcomeStore.setState((state) => ({
				...state,
				errors: { fnbType: "Pilih satu jenis usaha" },
			})),
		)
		expect(screen.getByText("Pilih satu jenis usaha")).toBeInTheDocument()
	})
})

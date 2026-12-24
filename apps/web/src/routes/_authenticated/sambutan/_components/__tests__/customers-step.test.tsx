import { screen } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { beforeEach, describe, expect, it } from "vitest"
import { CustomersStep } from "../customers-step.tsx"

setupApiServer()
beforeEach(resetWelcome)
const TITLE = "Siapa pelangganmu, dan berapa kisaran harganya?"

describe("CustomersStep", { timeout: 20_000 }, () => {
	it("starts with nobody chosen and the middle price tier selected", async () => {
		await renderPart(<CustomersStep />, TITLE)
		for (const name of ["Mahasiswa", "Pekerja kantor", "Keluarga", "Wisatawan"]) {
			expect(screen.getByRole("checkbox", { name })).not.toBeChecked()
		}
		expect(screen.getByRole("radio", { name: /Menengah/ })).toBeChecked()
		expect(screen.getByText("Boleh pilih lebih dari satu")).toBeInTheDocument()
	})

	it("collects several customers and lets the user take one back", async () => {
		const { user } = await renderPart(<CustomersStep />, TITLE)
		await user.click(screen.getByRole("checkbox", { name: "Mahasiswa" }))
		await user.click(screen.getByRole("checkbox", { name: "Keluarga" }))
		expect(welcomeStore.get().customers).toEqual(["mahasiswa", "keluarga"])
		await user.click(screen.getByRole("checkbox", { name: "Mahasiswa" }))
		expect(welcomeStore.get().customers).toEqual(["keluarga"])
	})

	it("changes the price tier with the keyboard", async () => {
		const { user } = await renderPart(<CustomersStep />, TITLE)
		screen.getByRole("radio", { name: /Menengah/ }).focus()
		await user.keyboard("{ArrowRight}")
		expect(welcomeStore.get().priceRange).toBe("premium")
		expect(screen.getByText("Rp15 rb sampai Rp35 rb")).toBeInTheDocument()
	})
})

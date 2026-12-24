import { screen, within } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { beforeEach, describe, expect, it } from "vitest"
import { DistrictField } from "../district-field.tsx"

setupApiServer()
beforeEach(resetWelcome)
const LABEL = "Kecamatan lokasi usahamu sekarang"

describe("DistrictField", { timeout: 20_000 }, () => {
	it("lists the 30 kecamatan alphabetically once loaded", async () => {
		const { user } = await renderPart(<DistrictField />, LABEL)
		const trigger = await screen.findByRole("button", { name: /Pilih kecamatan/ })
		await user.click(trigger)
		const options = within(await screen.findByRole("listbox")).getAllByRole("option")
		const names = options.map((option) => option.textContent ?? "")
		expect(names).toHaveLength(30)
		expect(names).toEqual([...names].sort((a, b) => a.localeCompare(b)))
	})

	it("stores the chosen kecamatan id and shows its name", async () => {
		const { user } = await renderPart(<DistrictField />, LABEL)
		await user.click(await screen.findByRole("button", { name: /Pilih kecamatan/ }))
		await user.click(
			within(await screen.findByRole("listbox")).getByRole("option", { name: "Kiaracondong" }),
		)
		expect(welcomeStore.get().areaId).toBe(15)
		expect(screen.getByRole("button", { name: /Kiaracondong/ })).toBeInTheDocument()
	})

	it("shows the stored inline error", async () => {
		await renderPart(<DistrictField />, LABEL)
		welcomeStore.setState((state) => ({
			...state,
			errors: { areaId: "Pilih kecamatan lokasi usahamu" },
		}))
		expect(await screen.findByText("Pilih kecamatan lokasi usahamu")).toBeInTheDocument()
	})

	it("tells the user and offers a retry when the list cannot be loaded", async () => {
		await renderPart(<DistrictField />, LABEL, {
			setup: () => mockServerError("get", "/api/areas"),
		})
		expect(await screen.findByText("Daftar kecamatan belum bisa dimuat.")).toBeInTheDocument()
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeEnabled()
		expect(screen.getByRole("button", { name: /Pilih kecamatan/ })).toBeDisabled()
		expect(document.body).not.toHaveTextContent(/INTERNAL|500|Rincian dari server/)
	})
})

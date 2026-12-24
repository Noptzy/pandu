import { screen } from "@testing-library/react"
import {
	chooseStage,
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { StageStep } from "../stage-step.tsx"

setupApiServer()
beforeEach(resetWelcome)

describe("StageStep", { timeout: 20_000 }, () => {
	it("asks the stage question with three choices and no district yet", async () => {
		await renderPart(<StageStep />, "Usahamu sekarang di tahap mana?")
		expect(screen.getAllByRole("radio")).toHaveLength(3)
		expect(screen.getByRole("radio", { name: /Baru mau buka/ })).not.toBeChecked()
		expect(screen.queryByRole("button", { name: /Kecamatan lokasi/ })).toBeNull()
	})

	it("records the chosen stage and reveals the district for a running business", async () => {
		const { user } = await renderPart(<StageStep />, "Usahamu sekarang di tahap mana?")
		await user.click(screen.getByRole("radio", { name: /Sudah jalan Aku mau memantau/ }))
		expect(welcomeStore.get().stage).toBe("jalan")
		expect(screen.getByRole("button", { name: /Kecamatan lokasi/ })).toBeVisible()
	})

	it("hides the district again for a new business", async () => {
		const { user } = await renderPart(<StageStep />, "Usahamu sekarang di tahap mana?")
		await user.click(screen.getByRole("radio", { name: /Sudah jalan, mau buka cabang/ }))
		act(() => chooseStage("baru"))
		expect(screen.queryByRole("button", { name: /Kecamatan lokasi/ })).toBeNull()
	})

	it("shows the inline error under the choices", async () => {
		await renderPart(<StageStep />, "Usahamu sekarang di tahap mana?")
		act(() =>
			welcomeStore.setState((state) => ({
				...state,
				errors: { stage: "Pilih salah satu dari tiga pilihan" },
			})),
		)
		expect(screen.getByText("Pilih salah satu dari tiga pilihan")).toBeInTheDocument()
	})
})

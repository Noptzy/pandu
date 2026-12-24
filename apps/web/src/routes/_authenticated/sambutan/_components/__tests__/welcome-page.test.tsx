import { screen } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { WelcomePage } from "../welcome-page.tsx"

setupApiServer()
beforeEach(resetWelcome)

describe("WelcomePage", { timeout: 20_000 }, () => {
	it("opens on the stage question with the preview beside it", async () => {
		await renderPart(<WelcomePage />, "Usahamu sekarang di tahap mana?")
		expect(screen.getByRole("complementary")).toBeInTheDocument()
		expect(screen.getByRole("main")).toBeInTheDocument()
	})

	it.each([
		[1, "Usaha F&B apa yang kamu jalankan?"],
		[2, "Siapa pelangganmu, dan berapa kisaran harganya?"],
		[3, "Peta sudah disesuaikan untuk usahamu"],
	])("shows step %i with the matching question", async (step, title) => {
		await renderPart(<WelcomePage />, "Usahamu sekarang di tahap mana?")
		act(() => patchWelcome({ step }))
		expect(await screen.findByRole("heading", { level: 1, name: title })).toBeInTheDocument()
		expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1)
	})

	it("shows a general notice under the question", async () => {
		await renderPart(<WelcomePage />, "Usahamu sekarang di tahap mana?")
		act(() => patchWelcome({ notice: "Layanan sedang bermasalah, coba lagi sebentar." }))
		expect(
			await screen.findByText("Layanan sedang bermasalah, coba lagi sebentar."),
		).toBeInTheDocument()
	})
})

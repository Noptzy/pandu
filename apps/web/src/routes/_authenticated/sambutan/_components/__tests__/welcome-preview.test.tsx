import { screen, waitFor } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { beforeEach, describe, expect, it } from "vitest"
import { WelcomePreview } from "../welcome-preview.tsx"

setupApiServer()
beforeEach(resetWelcome)
const HEADING = "Peta F&B Kota Bandung"

describe("WelcomePreview", { timeout: 20_000 }, () => {
	it("starts as the spread map of the whole city", async () => {
		await renderPart(<WelcomePreview />, HEADING)
		expect(
			screen.getByRole("complementary", { name: "Peta yang menyesuaikan jawabanmu" }),
		).toBeInTheDocument()
		expect(screen.getByRole("img", { name: /warna kepadatan usaha F&B/ })).toBeInTheDocument()
		expect(screen.queryAllByRole("listitem")).toHaveLength(0)
	})

	it("switches to the score map with the real top three once a kind of business is chosen", async () => {
		patchWelcome({ stage: "baru", fnbType: "kopi" })
		await renderPart(<WelcomePreview />, "Skor tertinggi untuk kedai kopi")
		const items = await screen.findAllByRole("listitem")
		expect(items).toHaveLength(3)
		expect(items[0]).toHaveTextContent("1Kiaracondong70")
	})

	it("focuses the chosen kecamatan and shows its real counts", async () => {
		patchWelcome({ stage: "jalan", areaId: 15, fnbType: "kopi" })
		await renderPart(<WelcomePreview />, "Usahamu di Kiaracondong")
		await waitFor(() => expect(screen.getByText(/Ada 25 kafe dan 35 restoran/)).toBeInTheDocument())
		await waitFor(() => expect(document.querySelector("[data-focus-area='15']")).not.toBeNull())
	})
})

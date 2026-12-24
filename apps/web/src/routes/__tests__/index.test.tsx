import { act, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { stubWebgl } from "@web/components/features/orb/__tests__/fake-webgl.ts"
import { RASA_DEFAULTS, resetRasa, setRasa } from "@web/libs/dialkit"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderAt } from "@web/test-utils/render-app"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

const LANDING_LOAD_MS = 5000

setupApiServer()

beforeEach(() => {
	stubWebgl(null)
})

afterEach(() => {
	resetRasa()
	vi.restoreAllMocks()
})

async function openLanding() {
	const router = renderAt("/")
	const form = await screen.findByRole(
		"form",
		{ name: "Tanya asisten PANDU" },
		{ timeout: LANDING_LOAD_MS },
	)
	const box = within(form).getByRole("textbox", { name: "Tulis pertanyaan untuk asisten" })
	const heights = () =>
		[...form.querySelectorAll("rect")].map((rect) =>
			Number(Number(rect.getAttribute("height")).toFixed(2)),
		)
	return { router, form, box, heights }
}

describe("rute /", () => {
	it("memasang orb di kotak tanya hero dengan mata netral", async () => {
		const { form, heights } = await openLanding()

		expect(form.querySelector("[aria-hidden='true'] svg rect")).not.toBeNull()
		expect(heights()).toEqual([26, 26])
	})

	it("mengubah mata orb selama kolom tanya difokus", async () => {
		const user = userEvent.setup()
		const { box, heights } = await openLanding()

		await user.click(box)
		expect(heights()).toEqual([31.2, 31.2])

		await user.tab()
		expect(heights()).toEqual([26, 26])
	})

	it("memakai warna orb dari nilai rasa dan mengikuti perubahannya", async () => {
		const { form } = await openLanding()
		const sphere = () => form.querySelector("[style*='radial-gradient']")?.getAttribute("style")
		expect(sphere()).toContain("rgb(92, 50, 86)")

		act(() => setRasa({ ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, tubuh: "#102030" } }))

		expect(sphere()).toContain("rgb(16, 32, 48)")
	})

	it("tetap membuka halaman dengan bola cadangan saat WebGL tidak tersedia", async () => {
		const { form, heights } = await openLanding()

		expect(form.querySelector("canvas")).toBeNull()
		expect(form.querySelector("[style*='radial-gradient']")).not.toBeNull()
		expect(heights()).toHaveLength(2)
	})
})

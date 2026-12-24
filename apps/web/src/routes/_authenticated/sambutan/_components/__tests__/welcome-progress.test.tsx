import { screen } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockSession, recordBodies } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { HttpResponse } from "msw"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { WelcomeProgress } from "../welcome-progress.tsx"

setupApiServer()
beforeEach(resetWelcome)

describe("WelcomeProgress", { timeout: 20_000 }, () => {
	it("names the first of three steps and lights one bar", async () => {
		const { router } = await renderPart(<WelcomeProgress />, "Langkah 1 dari 3")
		expect(router).toBeDefined()
		expect(screen.getByText("Tahap usaha")).toBeInTheDocument()
		const bars = [...document.querySelectorAll("[data-on]")]
		expect(bars).toHaveLength(1)
		expect(screen.getByRole("status")).toHaveTextContent("Langkah 1 dari 3, Tahap usaha.")
	})

	it("lights more bars on later steps", async () => {
		await renderPart(<WelcomeProgress />, "Langkah 1 dari 3")
		act(() => patchWelcome({ step: 2 }))
		expect(await screen.findByText("Langkah 3 dari 3")).toBeInTheDocument()
		expect(document.querySelectorAll("[data-on]")).toHaveLength(3)
	})

	it("says Selesai on the summary and removes the skip button", async () => {
		await renderPart(<WelcomeProgress />, "Langkah 1 dari 3")
		act(() => patchWelcome({ step: 3 }))
		expect(await screen.findByText("Selesai")).toBeInTheDocument()
		expect(screen.queryByRole("button", { name: /Lewati/ })).toBeNull()
		expect(screen.getByRole("status")).toHaveTextContent("Selesai. Ringkasan jawaban ditampilkan.")
	})

	it("skips with the general settings and opens the dashboard", async () => {
		const seen = recordBodies("put", "/api/business", () => {
			mockSession(ONBOARDED_SESSION)
			return HttpResponse.json({ data: SAVED_BUSINESS })
		})
		const { user, router } = await renderPart(<WelcomeProgress />, "Langkah 1 dari 3")
		await user.click(screen.getByRole("button", { name: "Lewati, pakai pengaturan umum" }))
		await screen.findByText("Langkah 1 dari 3")
		await expectPath(router, "/app/chat")
		expect(seen.bodies).toEqual([
			{
				name: "Kopi Senja",
				stage: "baru",
				areaId: null,
				fnbType: "kopi",
				customers: [],
				priceRange: "menengah",
			},
		])
	})
})

async function expectPath(router: { state: { location: { pathname: string } } }, path: string) {
	await import("@testing-library/react").then(({ waitFor }) =>
		waitFor(() => expect(router.state.location.pathname).toBe(path)),
	)
}

import { waitFor } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { useWelcomePreview } from "../use-welcome-preview.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
	mockThirtyAreas()
})

describe("useWelcomePreview", { timeout: 20_000 }, () => {
	it("is the spread map with the default card before any answer", async () => {
		const hook = await mountHook(useWelcomePreview)
		expect(hook.value()).toMatchObject({
			mode: "sebaran",
			title: "Peta F&B Kota Bandung",
			focusId: null,
		})
		expect(hook.value().top).toEqual([])
	})

	it("scores the map and lists the top three once the kind of business is known", async () => {
		patchWelcome({ stage: "baru", fnbType: "kopi" })
		const hook = await mountHook(useWelcomePreview)
		await waitFor(() => expect(hook.value().top).toHaveLength(3))
		expect(hook.value().mode).toBe("kopi")
		expect(hook.value().top.map((area) => area.name)).toEqual([
			"Kiaracondong",
			"Bojongloa Kaler",
			"Bandung Kulon",
		])
	})

	it("asks for the detail of the chosen kecamatan only for a running business", async () => {
		const asked: string[] = []
		apiServer.use(
			http.get("/api/areas/:id", ({ params }) => {
				asked.push(String(params.id))
				return HttpResponse.json({ data: {} })
			}),
		)
		patchWelcome({ stage: "baru", areaId: null })
		const fresh = await mountHook(useWelcomePreview)
		await new Promise((resolve) => setTimeout(resolve, 60))
		expect(asked).toEqual([])
		expect(fresh.value().focusId).toBeNull()
	})

	it("focuses the chosen kecamatan", async () => {
		patchWelcome({ stage: "jalan", areaId: 15, fnbType: "kopi" })
		const hook = await mountHook(useWelcomePreview)
		await waitFor(() => expect(hook.value().title).toBe("Usahamu di Kiaracondong"))
		expect(hook.value().focusId).toBe(15)
	})
})

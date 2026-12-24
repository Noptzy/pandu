import { waitFor } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { beforeEach, describe, expect, it } from "vitest"
import { useSummaryStep } from "../use-summary-step.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
	mockThirtyAreas()
})

describe("useSummaryStep", { timeout: 20_000 }, () => {
	it("builds the summary rows from the answers and the loaded ranking", async () => {
		patchWelcome({
			stage: "cabang",
			areaId: 15,
			fnbType: "makan",
			customers: ["wisatawan"],
			priceRange: "premium",
		})
		const hook = await mountHook(useSummaryStep)
		await waitFor(() =>
			expect(hook.value().rows.some((row) => row.label === "Lokasi sekarang")).toBe(true),
		)
		expect(hook.value().rows.map((row) => row.value)).toEqual([
			"Mau buka cabang",
			"Kiaracondong",
			"Warung makan",
			"Wisatawan",
			"Premium",
			"Warung makan, 6 faktor",
		])
		expect(hook.value().note).toContain("untuk warung makan")
	})

	it("keeps the note empty before the ranking is loaded", async () => {
		patchWelcome({ stage: "jalan", areaId: 15, fnbType: "kopi" })
		const hook = await mountHook(useSummaryStep)
		expect(hook.value().note).toBe("")
	})
})

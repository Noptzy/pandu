import { waitFor } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockSession, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { useWelcomeProgress } from "../use-welcome-progress.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
})

describe("useWelcomeProgress", { timeout: 20_000 }, () => {
	it("counts steps out of three and lights the bars up to the current one", async () => {
		const hook = await mountHook(useWelcomeProgress)
		expect(hook.value()).toMatchObject({
			label: "Langkah 1 dari 3",
			name: "Tahap usaha",
			canSkip: true,
		})
		expect(hook.value().bars.map((bar) => bar.on)).toEqual([true, false, false])
		act(() => patchWelcome({ step: 1 }))
		expect(hook.value().bars.map((bar) => bar.on)).toEqual([true, true, false])
		expect(hook.value().status).toBe("Langkah 2 dari 3, Jenis usaha.")
	})

	it("ends with Selesai and no skip on the summary", async () => {
		const hook = await mountHook(useWelcomeProgress)
		act(() => patchWelcome({ step: 3 }))
		expect(hook.value()).toMatchObject({ label: "Selesai", name: "Ringkasan", canSkip: false })
		expect(hook.value().bars.every((bar) => bar.on)).toBe(true)
	})

	it("saves the general settings when skipped", async () => {
		const seen = recordBodies("put", "/api/business", () => {
			mockSession(ONBOARDED_SESSION)
			return HttpResponse.json({ data: SAVED_BUSINESS })
		})
		const hook = await mountHook(useWelcomeProgress)
		await waitFor(() => expect(hook.queryClient.getQueryData(["auth", "session"])).toBeTruthy())
		act(() => hook.value().skip())
		await waitFor(() => expect(seen.bodies).toHaveLength(1))
		expect(seen.bodies[0]).toMatchObject({
			stage: "baru",
			areaId: null,
			fnbType: "kopi",
			priceRange: "menengah",
		})
	})
	async function mountRetake(url = "/sambutan?ulang=ya") {
		const hook = await mountHook(useWelcomeProgress, createTestQueryClient(), url)
		await waitFor(() => expect(hook.queryClient.getQueryData(["auth", "session"])).toBeTruthy())
		return hook
	}

	it("offers Batal to an onboarded user who is answering again, also on the summary", async () => {
		mockSession(ONBOARDED_SESSION)
		const hook = await mountRetake()
		await waitFor(() => expect(hook.value().skipText).toBe("Batal"))
		expect(hook.value().skipLabel).toBe("Batal, kembali ke Pengaturan")
		act(() => patchWelcome({ step: 3 }))
		expect(hook.value().canSkip).toBe(true)
	})

	it("cancels back to Pengaturan without saving anything", async () => {
		const seen = recordBodies("put", "/api/business", () => new HttpResponse(null))
		mockSession(ONBOARDED_SESSION)
		const hook = await mountRetake()
		await waitFor(() => expect(hook.value().skipText).toBe("Batal"))
		patchWelcome({ step: 1 })
		act(() => hook.value().skip())
		await waitFor(() => expect(hook.router.state.location.pathname).toBe("/app/pengaturan"))
		await waitFor(() => expect(welcomeStore.get().step).toBe(0))
		expect(seen.bodies).toEqual([])
	})

	it("keeps Lewati for a new user even with the retake flag", async () => {
		const hook = await mountRetake()
		expect(hook.value()).toMatchObject({ skipText: "Lewati", canSkip: true })
	})

	it("keeps Lewati for an onboarded user without the flag", async () => {
		mockSession(ONBOARDED_SESSION)
		const hook = await mountRetake("/sambutan?ulang=tidak")
		expect(hook.value().skipText).toBe("Lewati")
	})
})

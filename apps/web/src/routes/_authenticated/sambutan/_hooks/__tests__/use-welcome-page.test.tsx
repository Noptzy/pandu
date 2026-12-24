import {
	patchWelcome,
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { useWelcomePage } from "../use-welcome-page.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
})

describe("useWelcomePage", { timeout: 20_000 }, () => {
	it("starts at the first step, moving forward", async () => {
		const hook = await mountHook(useWelcomePage)
		expect(hook.value()).toMatchObject({ step: 0, headingId: "h-tahap", notice: null })
		expect(hook.value().wentBack).toBe(false)
	})

	it("follows the step and the notice of the store", async () => {
		const hook = await mountHook(useWelcomePage)
		act(() => patchWelcome({ step: 2, notice: "Gagal" }))
		expect(hook.value()).toMatchObject({ step: 2, headingId: "h-pelanggan", notice: "Gagal" })
	})

	it("never points past the last heading", async () => {
		const hook = await mountHook(useWelcomePage)
		act(() => patchWelcome({ step: 99 }))
		expect(hook.value().headingId).toBe("h-selesai")
	})

	it("hands the page one submit that does the same as pressing Lanjut", async () => {
		const hook = await mountHook(useWelcomePage)
		act(() => hook.value().onSubmit())
		expect(welcomeStore.get().step).toBe(0)
		expect(welcomeStore.get().errors.stage).toBe("Pilih salah satu dari tiga pilihan")
		act(() => patchWelcome({ stage: "baru", fnbType: "kopi" }))
		act(() => hook.value().onSubmit())
		expect(welcomeStore.get().step).toBe(1)
	})
})

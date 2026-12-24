import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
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
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { useWelcomeActions } from "../use-welcome-actions.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
})
afterEach(clearToasts)

describe("useWelcomeActions", { timeout: 20_000 }, () => {
	it("labels the button per step and only offers back after the first", async () => {
		const hook = await mountHook(useWelcomeActions)
		expect(hook.value()).toMatchObject({ nextLabel: "Lanjut", canGoBack: false })
		act(() => patchWelcome({ step: 2 }))
		expect(hook.value()).toMatchObject({ nextLabel: "Lihat hasil", canGoBack: true })
		act(() => patchWelcome({ step: 3 }))
		expect(hook.value().nextLabel).toBe("Mulai pakai PANDU")
	})

	it("stops on a missing answer with an inline error and a toast", async () => {
		const hook = await mountHook(useWelcomeActions)
		act(() => hook.value().next())
		expect(welcomeStore.get().step).toBe(0)
		expect(welcomeStore.get().errors.stage).toBeTruthy()
		expect(toastStore.get().items).toHaveLength(1)
	})

	it("replaces the previous toast instead of stacking them", async () => {
		const hook = await mountHook(useWelcomeActions)
		act(() => hook.value().next())
		act(() => hook.value().next())
		expect(toastStore.get().items).toHaveLength(1)
	})

	it("moves forward on a valid answer and clears the notice", async () => {
		patchWelcome({ stage: "baru", notice: "lama" })
		const hook = await mountHook(useWelcomeActions)
		act(() => hook.value().next())
		expect(welcomeStore.get()).toMatchObject({ step: 1, notice: null })
	})

	it("goes back but never below the first step", async () => {
		patchWelcome({ stage: "baru", step: 1 })
		const hook = await mountHook(useWelcomeActions)
		act(() => hook.value().back())
		expect(welcomeStore.get().step).toBe(0)
		act(() => hook.value().back())
		expect(welcomeStore.get().step).toBe(0)
	})

	it("ignores next and back while saving", async () => {
		patchWelcome({ stage: "baru", step: 1, submitting: true })
		const hook = await mountHook(useWelcomeActions)
		act(() => hook.value().next())
		act(() => hook.value().back())
		expect(welcomeStore.get().step).toBe(1)
		expect(hook.value().isSubmitting).toBe(true)
	})
})

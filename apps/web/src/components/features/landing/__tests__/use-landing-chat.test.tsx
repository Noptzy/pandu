import { act, waitFor } from "@testing-library/react"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { landingActions, landingStore } from "../landing-store.ts"
import { useLandingChat } from "../use-landing-chat.ts"

afterEach(() => landingActions.reset())

describe("useLandingChat", () => {
	it("meneruskan pertanyaan dari hero sekali saja", async () => {
		const hook = await mountHook(useLandingChat)
		act(() => landingActions.ask("Cari area sepi pesaing"))
		expect(hook.value().question).toBe("Cari area sepi pesaing")
		act(() => hook.value().clearQuestion())
		expect(landingStore.get().question).toBeUndefined()
	})

	it("membuka peta publik", async () => {
		const hook = await mountHook(useLandingChat)
		act(() => hook.value().openMap())
		await waitFor(() => expect(hook.router.state.location.pathname).toBe("/peta"))
	})
})

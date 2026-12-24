import { act, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { describe, expect, it } from "vitest"
import { useBusinessMenu } from "../use-business-menu.ts"

setupApiServer()

describe("useBusinessMenu", () => {
	it("merapikan nama dan membuat inisial", async () => {
		const hook = await mountHook(() => useBusinessMenu("  Warung Bu Tini "))
		expect(hook.value()).toMatchObject({
			name: "Warung Bu Tini",
			initials: "WB",
			triggerLabel: "Menu usaha Warung Bu Tini",
		})
	})

	it("tetap berlabel saat nama belum ada", async () => {
		const hook = await mountHook(() => useBusinessMenu(null))
		expect(hook.value()).toMatchObject({ name: "", triggerLabel: "Menu usaha" })
	})

	it("membuka Pengaturan", async () => {
		const hook = await mountHook(() => useBusinessMenu("Kopi Senja"))
		act(() => hook.value().openSettings())
		await waitFor(() => expect(hook.router.state.location.pathname).toBe("/app/pengaturan"))
	})
})

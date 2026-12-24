import { act, configure } from "@testing-library/react"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { describe, expect, it, vi } from "vitest"
import { useSaleDialog } from "../use-sale-dialog.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

describe("useSaleDialog", () => {
	it("membuka dan menutup", async () => {
		const hook = await mountHook(useSaleDialog)
		expect(hook.value().isOpen).toBe(false)
		act(() => hook.value().open())
		expect(hook.value().isOpen).toBe(true)
		act(() => hook.value().close())
		expect(hook.value().isOpen).toBe(false)
	})
})

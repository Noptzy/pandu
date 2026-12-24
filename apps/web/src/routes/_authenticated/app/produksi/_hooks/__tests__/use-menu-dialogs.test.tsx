import { act, configure } from "@testing-library/react"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { describe, expect, it, vi } from "vitest"
import { useMenuDialogs } from "../use-menu-dialogs.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

describe("useMenuDialogs", () => {
	it("membuka satu dialog pada satu waktu lalu menutupnya", async () => {
		const hook = await mountHook(useMenuDialogs)
		expect(hook.value().dialog).toBeNull()
		act(() => hook.value().add())
		expect(hook.value().dialog).toEqual({ kind: "form", item: null })
		act(() => hook.value().edit(menuItem()))
		expect(hook.value().dialog?.kind).toBe("form")
		act(() => hook.value().remove(menuItem()))
		expect(hook.value().dialog?.kind).toBe("delete")
		act(() => hook.value().close())
		expect(hook.value().dialog).toBeNull()
	})
})

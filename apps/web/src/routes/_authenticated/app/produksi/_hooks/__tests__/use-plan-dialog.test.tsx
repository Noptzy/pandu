import { act, waitFor } from "@testing-library/react"
import { mockPriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { setPlanDialog } from "@web/routes/_authenticated/app/produksi/_stores/plan-dialog-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { usePlanDialog } from "../use-plan-dialog.ts"

setupApiServer()
afterEach(() => act(() => setPlanDialog(false)))

describe("usePlanDialog", { timeout: 20_000 }, () => {
	it("menunggu angka datang sebelum dialog terbuka", async () => {
		mockPriority()
		const hook = await mountHook(usePlanDialog, createTestQueryClient())
		act(() => hook.value().open())
		await waitFor(() => expect(hook.value().isOpen).toBe(true))
		expect(hook.value().view?.rows).toHaveLength(2)
		act(() => hook.value().setOpen(false))
		expect(hook.value().isOpen).toBe(false)
	})
})

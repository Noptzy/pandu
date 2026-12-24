import { act, waitFor } from "@testing-library/react"
import { mockPriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useProductionPage } from "../use-production-page.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

describe("useProductionPage", { timeout: 20_000 }, () => {
	beforeEach(() => {
		resetRouteApi()
		mockSession(ONBOARDED_SESSION)
		mockPriority()
	})

	it("membuka tab dari alamat", async () => {
		resetRouteApi({ tab: "bobot" })
		const hook = await mountHook(useProductionPage, createTestQueryClient())
		expect(hook.value().tab).toBe("bobot")
	})

	it("menyiapkan rencana begitu urutannya datang", async () => {
		const hook = await mountHook(useProductionPage, createTestQueryClient())
		await waitFor(() => expect(hook.value().plan.isReady).toBe(true))
		expect(hook.value().plan.isOpen).toBe(false)
	})

	it("membuka tab pilihan dan menolak tab asing", async () => {
		const hook = await mountHook(useProductionPage, createTestQueryClient())
		act(() => {
			hook.value().selectTab("menu")
			hook.value().selectTab("apa")
		})
		expect(routeApiState.navigate.mock.calls).toEqual([
			[{ search: { tab: "menu" } }],
			[{ search: {} }],
		])
	})
})

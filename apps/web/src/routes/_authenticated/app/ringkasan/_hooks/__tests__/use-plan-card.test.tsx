import { act, waitFor } from "@testing-library/react"
import {
	EMPTY_PRIORITY,
	mockHome,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { describe, expect, it } from "vitest"
import { usePlanCard } from "../use-plan-card.ts"

setupApiServer()

const mount = () => mountHook(usePlanCard, createTestQueryClient())

describe("usePlanCard", { timeout: 20_000 }, () => {
	it("menampilkan rencana bila ada yang perlu dibuat", async () => {
		mockHome()
		const hook = await mount()
		await waitFor(() => expect(hook.value().card?.title).toBe("Besok buat 118 porsi, 2 menu"))
		expect(hook.value()).toMatchObject({ prompt: null, isUsed: false, hasFailed: false })
	})

	it("mengganti rencana dengan ajakan saat menu masih kosong", async () => {
		mockHome({ priority: EMPTY_PRIORITY })
		const hook = await mount()
		await waitFor(() => expect(hook.value().prompt?.action).toBe("Tambah menu"))
		expect(hook.value().card).toBeNull()
	})

	it("pulih setelah dicoba lagi", async () => {
		mockHome()
		mockServerError("get", "/api/production/priority")
		const hook = await mount()
		await waitFor(() => expect(hook.value().hasFailed).toBe(true), { timeout: 15_000 })
		mockHome()
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().card).not.toBeNull())
	})
})

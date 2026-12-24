import { act, waitFor } from "@testing-library/react"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockServerError } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { useProfileCard } from "../use-profile-card.ts"

setupApiServer()

function mockBusiness() {
	apiServer.use(http.get("/api/business", () => HttpResponse.json({ data: SAVED_BUSINESS })))
}

describe("useProfileCard", () => {
	it("memuat lalu memberi profil usaha", async () => {
		mockBusiness()
		const hook = await mountHook(useProfileCard, createTestQueryClient())
		await waitFor(() => expect(hook.value().business).toEqual(SAVED_BUSINESS))
		expect(hook.value()).toMatchObject({ isLoading: false, isFailed: false })
	})

	it("menyatakan gagal dan bisa mencoba lagi", async () => {
		mockServerError("get", "/api/business")
		const hook = await mountHook(useProfileCard, createTestQueryClient())
		await waitFor(() => expect(hook.value().isFailed).toBe(true), { timeout: 5_000 })
		expect(hook.value().business).toBeNull()
		mockBusiness()
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().business).toEqual(SAVED_BUSINESS))
		expect(hook.value().isFailed).toBe(false)
	})
})

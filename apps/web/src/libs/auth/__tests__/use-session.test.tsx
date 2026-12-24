import { renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockServerError, mockSession } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { useSession } from "../use-session.ts"

setupApiServer()

describe("useSession", () => {
	it("starts without data and then holds the session", async () => {
		mockSession(ONBOARDED_SESSION)
		const { result } = renderHook(() => useSession(), {
			wrapper: queryWrapper(createTestQueryClient()),
		})
		expect(result.current.data).toBeUndefined()
		await waitFor(() => expect(result.current.data).toEqual(ONBOARDED_SESSION))
	})

	it("holds null when nobody is signed in", async () => {
		mockSession(null)
		const { result } = renderHook(() => useSession(), {
			wrapper: queryWrapper(createTestQueryClient()),
		})
		await waitFor(() => expect(result.current.isSuccess).toBe(true))
		expect(result.current.data).toBeNull()
	})

	it("reads the session already in the cache without asking again", () => {
		const client = createTestQueryClient()
		client.setQueryData(authKeys.session, ONBOARDED_SESSION)
		const { result } = renderHook(() => useSession(), { wrapper: queryWrapper(client) })
		expect(result.current.data).toEqual(ONBOARDED_SESSION)
	})

	it("reports an error on a server failure", async () => {
		mockServerError("get", "/api/auth/me")
		const { result } = renderHook(() => useSession(), {
			wrapper: queryWrapper(createTestQueryClient()),
		})
		await waitFor(() => expect(result.current.isError).toBe(true))
		expect(result.current.data).toBeUndefined()
	})
})

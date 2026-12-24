import { act, renderHook } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { startSession } from "../session-state.ts"
import { LOGOUT_FAILED_TOAST_TITLE, useLogout } from "../use-logout.ts"

setupApiServer()

afterEach(() => clearToasts())

function mountLogout() {
	const client = createTestQueryClient()
	startSession(client, ONBOARDED_SESSION)
	client.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
	const hook = renderHook(() => useLogout(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useLogout", () => {
	it("posts without a body but with the JSON Content-Type and resolves on 204", async () => {
		const seen = recordBodies(
			"post",
			"/api/auth/logout",
			() => new HttpResponse(null, { status: 204 }),
		)
		const { result } = mountLogout()
		await act(() => result.current.mutateAsync())
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
		expect(seen.bodies).toEqual([null])
	})

	it("rejects on a 500", async () => {
		mockServerError("post", "/api/auth/logout")
		const { result } = mountLogout()
		await act(async () => {
			await expect(result.current.mutateAsync()).rejects.toMatchObject({ status: 500 })
		})
	})

	it("rejects when the network drops", async () => {
		mockNetworkFailure("post", "/api/auth/logout")
		const { result } = mountLogout()
		await act(async () => {
			await expect(result.current.mutateAsync()).rejects.toMatchObject({ name: "NetworkError" })
		})
	})

	it("can be called again after a failure", async () => {
		let calls = 0
		apiServer.use(
			http.post("/api/auth/logout", () => {
				calls += 1
				return calls === 1 ? HttpResponse.error() : new HttpResponse(null, { status: 204 })
			}),
		)
		const { result } = mountLogout()
		await act(async () => {
			await result.current.mutateAsync().catch(() => undefined)
		})
		await act(() => result.current.mutateAsync())
		expect(calls).toBe(2)
	})
})

describe("useLogout and the session", () => {
	it("empties the cache and the session only after the server confirmed", async () => {
		apiServer.use(http.post("/api/auth/logout", () => new HttpResponse(null, { status: 204 })))
		const { client, result } = mountLogout()
		await act(() => result.current.mutateAsync())
		expect(client.getQueryData(["areas", "list", "coffee"])).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(toastStore.get().items).toHaveLength(0)
	})

	it.each([
		["a 500", () => mockServerError("post", "/api/auth/logout")],
		[
			"a 503",
			() =>
				apiServer.use(
					http.post("/api/auth/logout", () =>
						problemResponse({ status: 503, code: "UNAVAILABLE" }),
					),
				),
		],
		["a dropped network", () => mockNetworkFailure("post", "/api/auth/logout")],
		[
			"a 429",
			() =>
				apiServer.use(
					http.post("/api/auth/logout", () =>
						problemResponse({ status: 429, code: "TOO_MANY_REQUESTS" }),
					),
				),
		],
	])("keeps the user signed in and says so after %s", async (_name, arrange) => {
		arrange()
		const { client, result } = mountLogout()
		await act(async () => {
			await result.current.mutateAsync().catch(() => undefined)
		})
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		expect(client.getQueryData(["areas", "list", "coffee"])).toEqual([1, 2, 3])
		const [toast] = toastStore.get().items
		expect(toast).toMatchObject({ kind: "danger", title: LOGOUT_FAILED_TOAST_TITLE })
		expect(toast?.text).not.toMatch(/500|503|network|fetch|Rincian/i)
	})

	it("treats a 401 as already signed out because the server no longer knows the session", async () => {
		apiServer.use(
			http.post("/api/auth/logout", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const { client, result } = mountLogout()
		await act(() => result.current.mutateAsync())
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("signs out after a failed attempt when the user tries again", async () => {
		let calls = 0
		apiServer.use(
			http.post("/api/auth/logout", () => {
				calls += 1
				return calls === 1
					? problemResponse({ status: 500, code: "INTERNAL_ERROR" })
					: new HttpResponse(null, { status: 204 })
			}),
		)
		const { client, result } = mountLogout()
		await act(async () => {
			await result.current.mutateAsync().catch(() => undefined)
		})
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		await act(() => result.current.mutateAsync())
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})
})

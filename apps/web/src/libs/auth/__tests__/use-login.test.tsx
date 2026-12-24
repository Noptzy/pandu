import { act, renderHook, waitFor } from "@testing-library/react"
import { ApiError, NetworkError } from "@web/libs/api"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockRateLimit, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { delay, HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { useLogin } from "../use-login.ts"

setupApiServer()

const CREDENTIALS = { email: "rani@kopisenja.id", password: "kata-sandi-panjang" }

function mountLogin() {
	const client = createTestQueryClient()
	const hook = renderHook(() => useLogin(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useLogin", () => {
	it("posts the credentials as JSON and caches the returned session", async () => {
		const seen = recordBodies("post", "/api/auth/login", () =>
			HttpResponse.json({ data: ONBOARDED_SESSION }),
		)
		const { client, result } = mountLogin()
		await act(() => result.current.mutateAsync(CREDENTIALS))
		expect(seen.bodies).toEqual([CREDENTIALS])
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("caches a not yet onboarded session as it is", async () => {
		apiServer.use(http.post("/api/auth/login", () => HttpResponse.json({ data: FRESH_SESSION })))
		const { client, result } = mountLogin()
		await act(() => result.current.mutateAsync(CREDENTIALS))
		expect(client.getQueryData<typeof FRESH_SESSION>(authKeys.session)?.onboarded).toBe(false)
	})

	it("fails with a 401 and leaves the cache alone", async () => {
		apiServer.use(
			http.post("/api/auth/login", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const { client, result } = mountLogin()
		await act(async () => {
			await expect(result.current.mutateAsync(CREDENTIALS)).rejects.toMatchObject({ status: 401 })
		})
		expect(client.getQueryData(authKeys.session)).toBeUndefined()
	})

	it("fails with the Retry-After of a 429", async () => {
		mockRateLimit("/api/auth/login", 60)
		const { result } = mountLogin()
		await act(async () => {
			await expect(result.current.mutateAsync(CREDENTIALS)).rejects.toMatchObject({
				status: 429,
				retryAfter: 60,
			})
		})
	})

	it("fails with a network error and never retries the mutation", async () => {
		let calls = 0
		apiServer.use(
			http.post("/api/auth/login", () => {
				calls += 1
				return HttpResponse.error()
			}),
		)
		const { result } = mountLogin()
		await act(async () => {
			await expect(result.current.mutateAsync(CREDENTIALS)).rejects.toBeInstanceOf(NetworkError)
		})
		expect(calls).toBe(1)
		mockNetworkFailure("post", "/api/auth/login")
	})

	it("fails with an ApiError on a 200 without data", async () => {
		apiServer.use(http.post("/api/auth/login", () => HttpResponse.json({})))
		const { result } = mountLogin()
		await act(async () => {
			await expect(result.current.mutateAsync(CREDENTIALS)).rejects.toBeInstanceOf(ApiError)
		})
	})

	it("is pending while a slow answer is on its way", async () => {
		apiServer.use(
			http.post("/api/auth/login", async () => {
				await delay(100)
				return HttpResponse.json({ data: ONBOARDED_SESSION })
			}),
		)
		const { result } = mountLogin()
		act(() => {
			void result.current.mutateAsync(CREDENTIALS)
		})
		await waitFor(() => expect(result.current.isPending).toBe(true))
		await waitFor(() => expect(result.current.isSuccess).toBe(true))
	})
})

describe("useLogin and the previous person's data", () => {
	it("throws away every cached query when a login succeeds", async () => {
		apiServer.use(
			http.post("/api/auth/login", () => HttpResponse.json({ data: ONBOARDED_SESSION })),
		)
		const { client, result } = mountLogin()
		client.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		client.setQueryData(authKeys.business, { id: "milik-pengguna-lama" })
		await act(() => result.current.mutateAsync(CREDENTIALS))
		expect(client.getQueryData(["areas", "list", "coffee"])).toBeUndefined()
		expect(client.getQueryData(authKeys.business)).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("keeps the cache when the login fails", async () => {
		mockNetworkFailure("post", "/api/auth/login")
		const { client, result } = mountLogin()
		client.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		await act(async () => {
			await expect(result.current.mutateAsync(CREDENTIALS)).rejects.toBeInstanceOf(NetworkError)
		})
		expect(client.getQueryData(["areas", "list", "coffee"])).toEqual([1, 2, 3])
	})

	it("does not keep the typed password in the mutation cache after the form is gone", async () => {
		apiServer.use(
			http.post("/api/auth/login", () => HttpResponse.json({ data: ONBOARDED_SESSION })),
		)
		const { client, result, unmount } = mountLogin()
		await act(() => result.current.mutateAsync(CREDENTIALS))
		unmount()
		await waitFor(() => expect(client.getMutationCache().getAll()).toHaveLength(0))
	})

	it("drops the password as soon as the page resets the mutation after a failure", async () => {
		apiServer.use(
			http.post("/api/auth/login", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const { client, result } = mountLogin()
		await act(async () => {
			await result.current.mutateAsync(CREDENTIALS).catch(() => undefined)
		})
		act(() => result.current.reset())
		await waitFor(() => expect(client.getMutationCache().getAll()).toHaveLength(0))
	})
})

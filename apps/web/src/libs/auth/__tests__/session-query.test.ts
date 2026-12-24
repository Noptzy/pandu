import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, mockSession } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { authKeys } from "../keys.ts"
import { SESSION_CHECK_TIMEOUT_MS, sessionQueryOptions } from "../session-query.ts"

setupApiServer()

afterEach(() => vi.useRealTimers())

function fetchSession() {
	const client = createTestQueryClient()
	return { client, result: client.fetchQuery({ ...sessionQueryOptions(), retry: false }) }
}

describe("sessionQueryOptions", () => {
	it("uses the shared session key and a real stale time", () => {
		const options = sessionQueryOptions()
		expect(options.queryKey).toEqual(authKeys.session)
		expect(options.staleTime).toBeGreaterThan(0)
		expect(options.retry).toBeTypeOf("function")
	})

	it("returns the signed in session", async () => {
		mockSession(ONBOARDED_SESSION)
		const { client, result } = fetchSession()
		expect(await result).toEqual(ONBOARDED_SESSION)
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("keeps onboarded false for a new account", async () => {
		mockSession(FRESH_SESSION)
		expect((await fetchSession().result)?.onboarded).toBe(false)
	})

	it("resolves to null, not an error, when nobody is signed in", async () => {
		mockSession(null)
		const { client, result } = fetchSession()
		expect(await result).toBeNull()
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("fails on a 500 instead of pretending nobody is signed in", async () => {
		mockServerError("get", "/api/auth/me")
		await expect(fetchSession().result).rejects.toBeInstanceOf(ApiError)
	})

	it("fails when the network drops", async () => {
		mockNetworkFailure("get", "/api/auth/me")
		await expect(fetchSession().result).rejects.toBeInstanceOf(NetworkError)
	})

	it("fails on a 200 without data", async () => {
		apiServer.use(http.get("/api/auth/me", () => HttpResponse.json({})))
		await expect(fetchSession().result).rejects.toBeInstanceOf(ApiError)
	})

	it("fails on a 200 with a broken body", async () => {
		apiServer.use(http.get("/api/auth/me", () => new HttpResponse("<html>", { status: 200 })))
		await expect(fetchSession().result).rejects.toBeInstanceOf(ApiError)
	})

	it("does not retry a 401 or any 4xx", () => {
		const retry = sessionQueryOptions().retry
		const unauthorized = new ApiError({
			status: 401,
			code: "UNAUTHORIZED",
			requestId: null,
			errors: [],
		})
		expect(retry).toBeTypeOf("function")
		if (typeof retry === "function") expect(retry(0, unauthorized)).toBe(false)
	})
})

describe("session check deadline", () => {
	it("gives up after five seconds instead of the long request timeout", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		apiServer.use(http.get("/api/auth/me", () => new Promise<Response>(() => undefined)))
		const { result } = fetchSession()
		const settled = result.then(
			() => null,
			(error: unknown) => error,
		)
		await vi.advanceTimersByTimeAsync(SESSION_CHECK_TIMEOUT_MS)
		const error = await settled
		expect(SESSION_CHECK_TIMEOUT_MS).toBe(5000)
		expect(error).toBeInstanceOf(NetworkError)
		expect(error).toMatchObject({ reason: NETWORK_REASON.timeout })
	})

	it("never retries a timeout, with the same retry rule the app uses", async () => {
		const retry = sessionQueryOptions().retry
		if (typeof retry !== "function") throw new Error("retry must be a function")
		expect(retry(0, new NetworkError(NETWORK_REASON.timeout))).toBe(false)
		expect(retry(0, new NetworkError(NETWORK_REASON.network))).toBe(true)
	})
})

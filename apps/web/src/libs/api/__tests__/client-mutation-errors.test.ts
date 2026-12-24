import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { delay, HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { api, REQUEST_TIMEOUT_MS } from "../client.ts"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"

setupApiServer()

afterEach(() => {
	vi.useRealTimers()
	vi.restoreAllMocks()
})

const LOGIN = { email: "rani@kopisenja.id", password: "kata-sandi-panjang" }

describe("mutation errors", () => {
	it("keeps the per-field issues and request id of a 422", async () => {
		apiServer.use(
			http.post(
				"/api/auth/register",
				() =>
					new HttpResponse(
						JSON.stringify({
							code: "VALIDATION_FAILED",
							status: 422,
							detail: "SELECT * FROM user",
							requestId: "req-7",
							errors: [{ location: "body.email", code: "EMAIL_INVALID", detail: "SELECT 1" }],
						}),
						{ status: 422, headers: { "Content-Type": "application/problem+json" } },
					),
			),
		)
		const result = await api.POST("/auth/register", {
			name: "Rani",
			email: "x",
			password: "kata-sandi-panjang",
			businessName: "Kopi",
		})
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({
			status: 422,
			code: "VALIDATION_FAILED",
			requestId: "req-7",
			errors: [{ field: "email", code: "EMAIL_INVALID" }],
		})
		expect(JSON.stringify(result.error?.message)).not.toContain("SELECT")
	})

	it("reads Retry-After seconds of a 429", async () => {
		apiServer.use(
			http.post(
				"/api/auth/login",
				() =>
					new HttpResponse(JSON.stringify({ code: "TOO_MANY_REQUESTS", status: 429 }), {
						status: 429,
						headers: { "Content-Type": "application/problem+json", "Retry-After": "300" },
					}),
			),
		)
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toMatchObject({ status: 429, code: "TOO_MANY_REQUESTS", retryAfter: 300 })
	})

	it.each(["soon", "", "-4"])("treats Retry-After %j as unknown", async (value) => {
		apiServer.use(
			http.post(
				"/api/auth/login",
				() =>
					new HttpResponse(JSON.stringify({ code: "TOO_MANY_REQUESTS", status: 429 }), {
						status: 429,
						headers: { "Retry-After": value },
					}),
			),
		)
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toMatchObject({ status: 429, retryAfter: null })
	})

	it("reports a 401 login with the UNAUTHORIZED code", async () => {
		apiServer.use(
			http.post(
				"/api/auth/login",
				() =>
					new HttpResponse(JSON.stringify({ code: "UNAUTHORIZED", status: 401 }), { status: 401 }),
			),
		)
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toMatchObject({ status: 401, code: "UNAUTHORIZED" })
	})

	it("turns a dropped connection into a network error and never throws", async () => {
		apiServer.use(http.post("/api/auth/login", () => HttpResponse.error()))
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toBeInstanceOf(NetworkError)
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.network })
	})

	it("turns a 200 with a broken body into a malformed response error", async () => {
		apiServer.use(http.post("/api/auth/login", () => new HttpResponse("{oops", { status: 200 })))
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({ code: "UNKNOWN" })
	})

	it("times out a mutation that never answers", async () => {
		vi.useFakeTimers({ shouldAdvanceTime: true })
		apiServer.use(
			http.put("/api/business", async () => {
				await delay("infinite")
				return HttpResponse.json({})
			}),
		)
		const pending = api.PUT("/business", {
			name: "Kopi",
			stage: "baru",
			areaId: null,
			fnbType: "kopi",
			customers: [],
			priceRange: "menengah",
		})
		await vi.advanceTimersByTimeAsync(REQUEST_TIMEOUT_MS + 10)
		const result = await pending
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.timeout })
	})

	it("reports an aborted mutation as aborted", async () => {
		apiServer.use(
			http.post("/api/auth/login", async () => {
				await delay("infinite")
				return HttpResponse.json({})
			}),
		)
		const controller = new AbortController()
		const pending = api.POST("/auth/login", LOGIN, { signal: controller.signal })
		controller.abort()
		const result = await pending
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.aborted })
	})
})

import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { api, REQUEST_TIMEOUT_MS } from "../client.ts"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"

setupApiServer()

afterEach(() => {
	vi.useRealTimers()
})

describe("request shape", () => {
	afterEach(() => vi.restoreAllMocks())

	it("sends a same-origin JSON GET with the query string", async () => {
		const fetchSpy = vi.spyOn(globalThis, "fetch")
		const seen: URL[] = []
		apiServer.use(
			http.get("/api/areas", ({ request }) => {
				seen.push(new URL(request.url))
				return HttpResponse.json({ data: [] })
			}),
		)
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.error).toBeUndefined()
		expect(result.data).toEqual({ data: [] })
		expect(seen[0]?.pathname).toBe("/api/areas")
		expect(seen[0]?.searchParams.get("profile")).toBe("coffee")
		const [url, init] = fetchSpy.mock.calls[0] ?? []
		expect(url).toBe("/api/areas?profile=coffee")
		expect(init).toMatchObject({ method: "GET", credentials: "same-origin" })
		expect(init?.headers).toEqual({
			Accept: "application/json, application/geo+json, application/problem+json",
		})
		expect(init?.signal).toBeInstanceOf(AbortSignal)
		expect(init?.body).toBeUndefined()
	})

	it("fills the path parameter and keeps a comma list intact", async () => {
		const seen: URL[] = []
		apiServer.use(
			http.get("/api/areas/compare", ({ request }) => {
				seen.push(new URL(request.url))
				return HttpResponse.json({ data: {} })
			}),
			http.get("/api/areas/:id", ({ request, params }) => {
				seen.push(new URL(request.url))
				return HttpResponse.json({ data: { id: params.id } })
			}),
		)
		await api.GET("/areas/{id}", { params: { path: { id: 15 }, query: { profile: "eatery" } } })
		await api.GET("/areas/compare", { params: { query: { ids: "1,12", profile: "coffee" } } })
		expect(seen[0]?.pathname).toBe("/api/areas/15")
		expect(seen[1]?.searchParams.get("ids")).toBe("1,12")
	})

	it("needs no options for an endpoint without parameters", async () => {
		const result = await api.GET("/health")
		expect(result.data).toEqual({ status: "ok" })
	})
})

describe("network errors", () => {
	it("turns a dropped connection into a NetworkError", async () => {
		apiServer.use(http.get("/api/areas", () => HttpResponse.error()))
		const result = await api.GET("/areas", { params: { query: { profile: "coffee" } } })
		expect(result.data).toBeUndefined()
		expect(result.error).toBeInstanceOf(NetworkError)
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.network })
	})

	it("times out after 15 seconds and leaves no timer behind", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		apiServer.use(http.get("/api/areas", () => new Promise<Response>(() => undefined)))
		const pending = api.GET("/areas", { params: { query: { profile: "coffee" } } })
		await vi.advanceTimersByTimeAsync(REQUEST_TIMEOUT_MS - 1)
		expect(vi.getTimerCount()).toBe(1)
		await vi.advanceTimersByTimeAsync(1)
		const result = await pending
		expect(result.error).toBeInstanceOf(NetworkError)
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.timeout })
		expect(vi.getTimerCount()).toBe(0)
	})

	it("lets the caller shorten the timeout for one request", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		apiServer.use(http.get("/api/areas", () => new Promise<Response>(() => undefined)))
		let settled = false
		const pending = api
			.GET("/areas", { params: { query: { profile: "coffee" } }, timeoutMs: 5000 })
			.then((result) => {
				settled = true
				return result
			})
		await vi.advanceTimersByTimeAsync(4999)
		expect(settled).toBe(false)
		await vi.advanceTimersByTimeAsync(1)
		const result = await pending
		expect(result.error).toBeInstanceOf(NetworkError)
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.timeout })
	})

	it("reports a caller abort as aborted, not as a network failure", async () => {
		apiServer.use(http.get("/api/areas", () => new Promise<Response>(() => undefined)))
		const controller = new AbortController()
		const pending = api.GET("/areas", {
			params: { query: { profile: "coffee" } },
			signal: controller.signal,
		})
		controller.abort()
		const result = await pending
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.aborted })
	})

	it("reports an already-aborted signal without reaching the server", async () => {
		const reached = vi.fn()
		apiServer.use(
			http.get("/api/areas", () => {
				reached()
				return HttpResponse.json({ data: [] })
			}),
		)
		const result = await api.GET("/areas", {
			params: { query: { profile: "coffee" } },
			signal: AbortSignal.abort(),
		})
		expect(result.error).toMatchObject({ reason: NETWORK_REASON.aborted })
		expect(reached).not.toHaveBeenCalled()
	})

	it("stops listening to the caller's signal once the request is done", async () => {
		const controller = new AbortController()
		const remove = vi.spyOn(controller.signal, "removeEventListener")
		await api.GET("/health", { signal: controller.signal })
		expect(remove).toHaveBeenCalledWith("abort", expect.any(Function))
	})

	it("clears its timer after a success", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		const result = await api.GET("/health")
		expect(result.data).toEqual({ status: "ok" })
		expect(vi.getTimerCount()).toBe(0)
	})
})

describe("ETag and 304", () => {
	it("returns the body of a 200 that carries an ETag and cache headers", async () => {
		const result = await api.GET("/map/points")
		expect(result.error).toBeUndefined()
		expect(result.data?.type).toBe("FeatureCollection")
	})

	it("asks again without validators when a 304 arrives with no body", async () => {
		const seen: (string | null)[] = []
		apiServer.use(
			http.get("/api/map/points", ({ request }) => {
				const cache = request.headers.get("cache-control")
				seen.push(cache)
				if (cache === null)
					return new HttpResponse(null, { status: 304, headers: { ETag: '"v1"' } })
				return HttpResponse.json({ type: "FeatureCollection", features: [] })
			}),
		)
		const result = await api.GET("/map/points")
		expect(result.error).toBeUndefined()
		expect(result.data).toEqual({ type: "FeatureCollection", features: [] })
		expect(seen).toHaveLength(2)
		expect(seen[1]).toBe("no-cache")
	})

	it("gives up with an ApiError when the 304 repeats", async () => {
		const reached = vi.fn()
		apiServer.use(
			http.get("/api/map/points", () => {
				reached()
				return new HttpResponse(null, { status: 304 })
			}),
		)
		const result = await api.GET("/map/points")
		expect(reached).toHaveBeenCalledTimes(2)
		expect(result.error).toBeInstanceOf(ApiError)
		expect(result.error).toMatchObject({ status: 304, code: "UNKNOWN" })
	})
})

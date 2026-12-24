import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { api } from "../client.ts"

setupApiServer()

afterEach(() => {
	vi.useRealTimers()
	vi.restoreAllMocks()
})

const LOGIN = { email: "rani@kopisenja.id", password: "kata-sandi-panjang" }

describe("mutation request shape", () => {
	it("sends a JSON POST with the body, Content-Type and same-origin credentials", async () => {
		const fetchSpy = vi.spyOn(globalThis, "fetch")
		const seen: { body: unknown; type: string | null }[] = []
		apiServer.use(
			http.post("/api/auth/login", async ({ request }) => {
				seen.push({ body: await request.json(), type: request.headers.get("content-type") })
				return HttpResponse.json({ data: { onboarded: false } })
			}),
		)
		const result = await api.POST("/auth/login", LOGIN)
		expect(result.error).toBeUndefined()
		expect(result.data).toEqual({ data: { onboarded: false } })
		expect(seen).toEqual([{ body: LOGIN, type: "application/json" }])
		const [url, init] = fetchSpy.mock.calls[0] ?? []
		expect(url).toBe("/api/auth/login")
		expect(init).toMatchObject({ method: "POST", credentials: "same-origin" })
		expect(init?.headers).toMatchObject({ "Content-Type": "application/json" })
	})

	it("still sets Content-Type on a logout without a body and reads the 204 as null", async () => {
		const types: (string | null)[] = []
		apiServer.use(
			http.post("/api/auth/logout", ({ request }) => {
				types.push(request.headers.get("content-type"))
				return new HttpResponse(null, { status: 204 })
			}),
		)
		const result = await api.POST("/auth/logout")
		expect(result).toEqual({ data: null })
		expect(types).toEqual(["application/json"])
	})

	it("sends a PUT with the whole body", async () => {
		const bodies: unknown[] = []
		apiServer.use(
			http.put("/api/business", async ({ request }) => {
				bodies.push(await request.json())
				return HttpResponse.json({ data: { onboarded: true } })
			}),
		)
		const payload = {
			name: "Kopi Senja",
			stage: "baru",
			areaId: null,
			fnbType: "kopi",
			customers: [],
			priceRange: "menengah",
		}
		const result = await api.PUT("/business", payload)
		expect(result.data).toEqual({ data: { onboarded: true } })
		expect(bodies).toEqual([payload])
	})

	it("keeps unicode and emoji in the body byte for byte", async () => {
		const bodies: unknown[] = []
		apiServer.use(
			http.post("/api/auth/register", async ({ request }) => {
				bodies.push(await request.json())
				return HttpResponse.json({ data: {} }, { status: 201 })
			}),
		)
		const body = {
			name: "Ráni 😀 Lestari",
			email: "rani@kopisenja.id",
			password: "k".repeat(128),
			businessName: "Kedai “Senja” ☕",
		}
		const result = await api.POST("/auth/register", body)
		expect(result.error).toBeUndefined()
		expect(bodies).toEqual([body])
	})
})

describe("mutations on an address with an id", () => {
	it("puts the id in the path and sends PATCH in capitals with the body", async () => {
		const fetchSpy = vi.spyOn(globalThis, "fetch")
		const bodies: unknown[] = []
		apiServer.use(
			http.patch("/api/menu/:id", async ({ request }) => {
				bodies.push(await request.json())
				return HttpResponse.json({ data: {} })
			}),
		)
		const result = await api.PATCH("/menu/{id}", { stock: 0 }, { params: { path: { id: "m-1" } } })
		expect(result.error).toBeUndefined()
		expect(bodies).toEqual([{ stock: 0 }])
		const [url, init] = fetchSpy.mock.calls[0] ?? []
		expect(url).toBe("/api/menu/m-1")
		expect(init?.method).toBe("PATCH")
	})

	it("deletes without a body and reads the 204 as null", async () => {
		const seen: { url: string; body: string }[] = []
		apiServer.use(
			http.delete("/api/watchlist/:id", async ({ request }) => {
				seen.push({ url: new URL(request.url).pathname, body: await request.text() })
				return new HttpResponse(null, { status: 204 })
			}),
		)
		const result = await api.DELETE("/watchlist/{id}", undefined, {
			params: { path: { id: "w-7" } },
		})
		expect(result).toEqual({ data: null })
		expect(seen).toEqual([{ url: "/api/watchlist/w-7", body: "" }])
	})

	it("never lets an id escape its path segment", async () => {
		const fetchSpy = vi.spyOn(globalThis, "fetch")
		fetchSpy.mockResolvedValue(new Response(null, { status: 204 }))
		await api.DELETE("/watchlist/{id}", undefined, {
			params: { path: { id: "../business?x=1#y" } },
		})
		expect(fetchSpy.mock.calls[0]?.[0]).toBe("/api/watchlist/..%2Fbusiness%3Fx%3D1%23y")
	})

	it("gives back an aborted result when the caller has already given up", async () => {
		const controller = new AbortController()
		controller.abort()
		const result = await api.POST("/approvals/{id}/reject", undefined, {
			params: { path: { id: "a-1" } },
			signal: controller.signal,
		})
		expect(result.error).toMatchObject({ name: "NetworkError", reason: "aborted" })
	})
})

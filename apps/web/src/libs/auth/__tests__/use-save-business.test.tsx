import { act, renderHook } from "@testing-library/react"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockFieldErrors, mockRateLimit, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { useSaveBusiness } from "../use-save-business.ts"

setupApiServer()

const PAYLOAD = {
	name: "Kopi Senja",
	stage: "jalan",
	areaId: 15,
	fnbType: "kopi",
	customers: ["mahasiswa"],
	priceRange: "menengah",
}

function mountSave(session = FRESH_SESSION) {
	const client = createTestQueryClient()
	client.setQueryData(authKeys.session, session)
	apiServer.use(http.get("/api/auth/me", () => HttpResponse.json({ data: ONBOARDED_SESSION })))
	const hook = renderHook(() => useSaveBusiness(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useSaveBusiness", () => {
	it("puts the whole payload as JSON", async () => {
		const seen = recordBodies("put", "/api/business", () =>
			HttpResponse.json({ data: SAVED_BUSINESS }),
		)
		const { result } = mountSave()
		await act(() => result.current.mutateAsync(PAYLOAD))
		expect(seen.bodies).toEqual([PAYLOAD])
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
	})

	it("marks the cached session onboarded before the promise resolves, so a guard sees it at once", async () => {
		apiServer.use(http.put("/api/business", () => HttpResponse.json({ data: SAVED_BUSINESS })))
		const { client, result } = mountSave()
		await act(() => result.current.mutateAsync(PAYLOAD))
		expect(client.getQueryData<typeof ONBOARDED_SESSION>(authKeys.session)?.onboarded).toBe(true)
		expect(client.getQueryData(authKeys.business)).toEqual(SAVED_BUSINESS)
	})

	it("keeps the session as it was when the server refuses", async () => {
		mockFieldErrors("put", "/api/business", 422, "VALIDATION_FAILED", [
			{ location: "body.areaId", code: "AREA_REQUIRED" },
		])
		const { client, result } = mountSave()
		await act(async () => {
			await expect(result.current.mutateAsync(PAYLOAD)).rejects.toMatchObject({
				status: 422,
				errors: [{ field: "areaId", code: "AREA_REQUIRED" }],
			})
		})
		expect(client.getQueryData<typeof FRESH_SESSION>(authKeys.session)?.onboarded).toBe(false)
	})

	it("fails on a 429 with Retry-After", async () => {
		mockRateLimit("/api/business", 30, "put")
		const { result } = mountSave()
		await act(async () => {
			await expect(result.current.mutateAsync(PAYLOAD)).rejects.toMatchObject({
				status: 429,
				retryAfter: 30,
			})
		})
	})

	it("fails when the network drops and does not retry", async () => {
		let calls = 0
		apiServer.use(
			http.put("/api/business", () => {
				calls += 1
				return HttpResponse.error()
			}),
		)
		const { result } = mountSave()
		await act(async () => {
			await expect(result.current.mutateAsync(PAYLOAD)).rejects.toMatchObject({
				name: "NetworkError",
			})
		})
		expect(calls).toBe(1)
	})
})

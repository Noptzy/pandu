import { act, renderHook, waitFor } from "@testing-library/react"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockFieldErrors, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { useRegister } from "../use-register.ts"

setupApiServer()

const FORM = {
	name: "Rani Lestari",
	email: "rani@kopisenja.id",
	password: "kata-sandi-panjang",
	businessName: "Kopi Senja",
}

function mountRegister() {
	const client = createTestQueryClient()
	const hook = renderHook(() => useRegister(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useRegister", () => {
	it("posts all four fields as JSON and caches the new, not yet onboarded session", async () => {
		const seen = recordBodies("post", "/api/auth/register", () =>
			HttpResponse.json({ data: FRESH_SESSION }, { status: 201 }),
		)
		const { client, result } = mountRegister()
		await act(() => result.current.mutateAsync(FORM))
		expect(seen.bodies).toEqual([FORM])
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
		expect(client.getQueryData(authKeys.session)).toEqual(FRESH_SESSION)
	})

	it("fails with the issues of a 409 EMAIL_TAKEN", async () => {
		mockFieldErrors("post", "/api/auth/register", 409, "CONFLICT", [
			{ location: "body.email", code: "EMAIL_TAKEN" },
		])
		const { client, result } = mountRegister()
		await act(async () => {
			await expect(result.current.mutateAsync(FORM)).rejects.toMatchObject({
				status: 409,
				errors: [{ field: "email", code: "EMAIL_TAKEN" }],
			})
		})
		expect(client.getQueryData(authKeys.session)).toBeUndefined()
	})

	it("fails with the issues of a 422 on every field", async () => {
		mockFieldErrors("post", "/api/auth/register", 422, "VALIDATION_FAILED", [
			{ location: "body.name", code: "NAME_TOO_SHORT" },
			{ location: "body.password", code: "PASSWORD_TOO_SHORT" },
		])
		const { result } = mountRegister()
		await act(async () => {
			await expect(result.current.mutateAsync(FORM)).rejects.toMatchObject({
				status: 422,
				errors: [
					{ field: "name", code: "NAME_TOO_SHORT" },
					{ field: "password", code: "PASSWORD_TOO_SHORT" },
				],
			})
		})
	})

	it("fails on a 500 without caching anything", async () => {
		mockServerError("post", "/api/auth/register")
		const { client, result } = mountRegister()
		await act(async () => {
			await expect(result.current.mutateAsync(FORM)).rejects.toMatchObject({ status: 500 })
		})
		expect(client.getQueryData(authKeys.session)).toBeUndefined()
	})

	it("fails when the network drops", async () => {
		apiServer.use(http.post("/api/auth/register", () => HttpResponse.error()))
		const { result } = mountRegister()
		await act(async () => {
			await expect(result.current.mutateAsync(FORM)).rejects.toMatchObject({ name: "NetworkError" })
		})
	})
})

describe("useRegister and the previous person's data", () => {
	it("throws away every cached query when the account is created", async () => {
		apiServer.use(
			http.post("/api/auth/register", () =>
				HttpResponse.json({ data: FRESH_SESSION }, { status: 201 }),
			),
		)
		const { client, result } = mountRegister()
		client.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		client.setQueryData(authKeys.business, { id: "milik-pengguna-lama" })
		await act(() => result.current.mutateAsync(FORM))
		expect(client.getQueryData(["areas", "list", "coffee"])).toBeUndefined()
		expect(client.getQueryData(authKeys.business)).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toEqual(FRESH_SESSION)
	})

	it("keeps the cache when registering fails", async () => {
		mockServerError("post", "/api/auth/register")
		const { client, result } = mountRegister()
		client.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		await act(async () => {
			await result.current.mutateAsync(FORM).catch(() => undefined)
		})
		expect(client.getQueryData(["areas", "list", "coffee"])).toEqual([1, 2, 3])
	})

	it("does not keep the typed password in the mutation cache after the form is gone", async () => {
		apiServer.use(
			http.post("/api/auth/register", () =>
				HttpResponse.json({ data: FRESH_SESSION }, { status: 201 }),
			),
		)
		const { client, result, unmount } = mountRegister()
		await act(() => result.current.mutateAsync(FORM))
		unmount()
		await waitFor(() => expect(client.getMutationCache().getAll()).toHaveLength(0))
	})
})

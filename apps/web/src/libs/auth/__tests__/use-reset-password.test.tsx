import { act, renderHook } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockFieldErrors, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { useResetPassword } from "../use-reset-password.ts"

setupApiServer()

const PATH = "/api/auth/reset-password"
const INPUT = { token: "t".repeat(43), password: "kata-sandi-baru-panjang" }

function mount() {
	const client = createTestQueryClient()
	client.setQueryData(authKeys.session, ONBOARDED_SESSION)
	client.setQueryData(["business"], { name: "Kopi Senja" })
	const hook = renderHook(() => useResetPassword(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useResetPassword", () => {
	it("posts token and password, then forgets the session and every cached answer", async () => {
		const seen = recordBodies("post", PATH, () => new HttpResponse(null, { status: 204 }))
		const { client, result } = mount()
		await act(() => result.current.mutateAsync(INPUT))
		expect(seen.bodies).toEqual([INPUT])
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(client.getQueryData(["business"])).toBeUndefined()
	})

	it("keeps the session when the link is rejected", async () => {
		mockFieldErrors("post", PATH, 422, "VALIDATION_FAILED", [
			{ location: "body.token", code: "RESET_TOKEN_INVALID" },
		])
		const { client, result } = mount()
		await act(async () => {
			await expect(result.current.mutateAsync(INPUT)).rejects.toMatchObject({ status: 422 })
		})
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("keeps the session on a server error", async () => {
		mockServerError("post", PATH)
		const { client, result } = mount()
		await act(async () => {
			await expect(result.current.mutateAsync(INPUT)).rejects.toMatchObject({ status: 500 })
		})
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})
})

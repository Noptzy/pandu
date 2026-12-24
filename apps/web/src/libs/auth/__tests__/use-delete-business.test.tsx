import { act, renderHook } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { BUSINESS_DELETED_TOAST, useDeleteBusiness } from "../use-delete-business.ts"

setupApiServer()
afterEach(clearToasts)

const PATH = "/api/business"
const INPUT = { confirmName: "Kopi Senja" }

function mount() {
	const client = createTestQueryClient()
	client.setQueryData(authKeys.session, ONBOARDED_SESSION)
	const hook = renderHook(() => useDeleteBusiness(), { wrapper: queryWrapper(client) })
	return { client, ...hook }
}

describe("useDeleteBusiness", () => {
	it("sends the typed name as JSON, ends the session and says so", async () => {
		const seen = recordBodies("delete", PATH, () => new HttpResponse(null, { status: 204 }))
		const { client, result } = mount()
		await act(() => result.current.mutateAsync(INPUT))
		expect(seen.bodies).toEqual([INPUT])
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(toastStore.get().items).toMatchObject([BUSINESS_DELETED_TOAST])
	})

	it.each([
		["a server error", () => mockServerError("delete", PATH)],
		["a dropped connection", () => mockNetworkFailure("delete", PATH)],
	])("does not claim success after %s", async (_name, arrange) => {
		arrange()
		const { client, result } = mount()
		await act(async () => {
			await expect(result.current.mutateAsync(INPUT)).rejects.toBeInstanceOf(Error)
		})
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		expect(toastStore.get().items).toEqual([])
	})
})

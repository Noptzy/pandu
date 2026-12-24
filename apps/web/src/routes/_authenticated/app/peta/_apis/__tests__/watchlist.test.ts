import { act, renderHook, waitFor } from "@testing-library/react"
import { queryKeys } from "@web/libs/api"
import {
	failWith,
	mockDashboardApi,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { useRemoveWatchlist, useSaveWatchlist } from "../watchlist.ts"

setupApiServer()

const INPUT = { areaId: 3, areaName: "Cibeunying Kidul", profile: "kopi", note: "x" } as const

function setup<T>(useHook: () => T) {
	const client = createTestQueryClient()
	const invalidate = vi.spyOn(client, "invalidateQueries")
	const hook = renderHook(useHook, { wrapper: queryWrapper(client) })
	return { hook, invalidate }
}

describe("mutasi incaran", () => {
	it("menyimpan lalu menyegarkan daftar", async () => {
		const api = mockDashboardApi()
		const feedback = { onSaved: vi.fn(), onFailed: vi.fn() }
		const { hook, invalidate } = setup(() => useSaveWatchlist(feedback))

		await act(() => hook.result.current.mutateAsync(INPUT))

		expect(api.saved).toEqual([{ areaId: 3, profile: "kopi", note: "x" }])
		expect(feedback.onSaved).toHaveBeenCalledWith(expect.objectContaining({ id: "w-new" }))
		expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.watchlist.all })
	})

	it("melaporkan penolakan dan tetap menyegarkan daftar", async () => {
		mockDashboardApi()
		failWith("post", "/api/watchlist", 409)
		const feedback = { onSaved: vi.fn(), onFailed: vi.fn() }
		const { hook, invalidate } = setup(() => useSaveWatchlist(feedback))

		act(() => hook.result.current.mutate(INPUT))

		await waitFor(() => expect(feedback.onFailed).toHaveBeenCalled())
		expect(feedback.onSaved).not.toHaveBeenCalled()
		expect(invalidate).toHaveBeenCalled()
	})

	it("menghapus satu item dengan jawaban kosong", async () => {
		const api = mockDashboardApi()
		const feedback = { onRemoved: vi.fn(), onFailed: vi.fn() }
		const { hook } = setup(() => useRemoveWatchlist(feedback))

		await act(() => hook.result.current.mutateAsync({ id: "w-1", areaName: "Coblong" }))

		expect(api.removed).toEqual(["w-1"])
		expect(feedback.onRemoved).toHaveBeenCalledWith({ id: "w-1", areaName: "Coblong" })
	})

	it("tidak menganggap terhapus saat jaringan putus", async () => {
		mockDashboardApi()
		apiServer.use(http.delete("/api/watchlist/:id", () => HttpResponse.error()))
		const feedback = { onRemoved: vi.fn(), onFailed: vi.fn() }
		const { hook } = setup(() => useRemoveWatchlist(feedback))

		act(() => hook.result.current.mutate({ id: "w-1", areaName: "Coblong" }))

		await waitFor(() => expect(feedback.onFailed).toHaveBeenCalled())
		expect(feedback.onRemoved).not.toHaveBeenCalled()
	})
})

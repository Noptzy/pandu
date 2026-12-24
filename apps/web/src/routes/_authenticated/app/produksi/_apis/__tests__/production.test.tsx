import { act, renderHook, waitFor } from "@testing-library/react"
import { queryKeys } from "@web/libs/api"
import {
	makePriority,
	mockPriority,
	mockWeights,
	PLAN_APPROVAL,
	SAVED_TERLARIS,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import {
	priorityQueryOptions,
	useRequestPlan,
	useSaveWeights,
	weightsQueryOptions,
} from "../production.ts"

setupApiServer()

describe("API produksi", () => {
	it("membaca prioritas dan bobot dari amplop data", async () => {
		mockPriority()
		mockWeights()
		const client = createTestQueryClient()
		await expect(client.fetchQuery(priorityQueryOptions())).resolves.toEqual(makePriority())
		await expect(client.fetchQuery(weightsQueryOptions())).resolves.toEqual(SAVED_TERLARIS)
	})

	it("melempar saat server gagal", async () => {
		mockServerError("get", "/api/production/priority")
		const client = createTestQueryClient()
		await expect(
			client.fetchQuery({ ...priorityQueryOptions(), retry: false }),
		).rejects.toMatchObject({ status: 500 })
	})

	it("menyimpan bobot lalu memuat ulang data produksi", async () => {
		const seen = recordBodies("put", "/api/production/weights", () =>
			HttpResponse.json({ data: SAVED_TERLARIS }),
		)
		const client = createTestQueryClient()
		const invalidate = vi.spyOn(client, "invalidateQueries")
		const hook = renderHook(useSaveWeights, { wrapper: queryWrapper(client) })
		await act(() => hook.result.current.mutateAsync({ preset: "untung" }))
		expect(seen.bodies).toEqual([{ preset: "untung" }])
		expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.production.all })
	})

	it("meminta rencana hanya sebagai persetujuan", async () => {
		apiServer.use(
			http.post("/api/production/plan", () =>
				HttpResponse.json({ data: PLAN_APPROVAL }, { status: 201 }),
			),
		)
		const client = createTestQueryClient()
		const invalidate = vi.spyOn(client, "invalidateQueries")
		const hook = renderHook(useRequestPlan, { wrapper: queryWrapper(client) })
		await act(async () => {
			await expect(hook.result.current.mutateAsync()).resolves.toEqual(PLAN_APPROVAL)
		})
		await waitFor(() =>
			expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.approvals.all }),
		)
		expect(invalidate).not.toHaveBeenCalledWith({ queryKey: queryKeys.production.all })
	})
})

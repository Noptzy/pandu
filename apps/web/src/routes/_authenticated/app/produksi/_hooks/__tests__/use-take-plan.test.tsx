import { act, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { mockPriority, PLAN_APPROVAL } from "../../__tests__/priority-fixtures.ts"
import { useTakePlan } from "../use-take-plan.ts"

setupApiServer()
beforeEach(clearToasts)

const PLAN = {
	...PLAN_APPROVAL,
	details: [
		{ label: "Menu dibuat", value: "2 menu" },
		{ label: "Es Kopi Susu", value: "40 gelas" },
		{ label: "Rice Bowl Ayam", value: "31 porsi" },
	],
}

function serve(plan: typeof PLAN) {
	const calls: string[] = []
	mockPriority()
	apiServer.use(
		http.get("/api/approvals", () => HttpResponse.json({ data: [] })),
		http.post("/api/production/plan", () => {
			calls.push("minta")
			return HttpResponse.json({ data: plan }, { status: 201 })
		}),
		http.post("/api/approvals/:id/:decision", ({ params }) => {
			calls.push(String(params.decision))
			const status = params.decision === "approve" ? "approved" : "rejected"
			return HttpResponse.json({ data: { ...plan, status } })
		}),
	)
	return calls
}

async function mount(onTaken = vi.fn()) {
	const hook = await mountHook(() => useTakePlan(onTaken), createTestQueryClient())
	await waitFor(() => expect(hook.value().isReady).toBe(true))
	return { hook, onTaken }
}

const toast = () => toastStore.get().items[0]?.title

describe("useTakePlan", { timeout: 20_000 }, () => {
	it("menyimpan persis angka yang dilihat pemilik", async () => {
		const calls = serve(PLAN)
		const { hook, onTaken } = await mount()
		act(() => hook.value().take())
		await waitFor(() => expect(onTaken).toHaveBeenCalledOnce())
		expect(calls).toEqual(["minta", "approve"])
		expect(toast()).toBe("Rencana besok dipakai")
	})

	it("tidak menyetujui angka yang berubah tanpa dilihat pemilik", async () => {
		const calls = serve({ ...PLAN, details: [{ label: "Es Kopi Susu", value: "99 gelas" }] })
		const { hook, onTaken } = await mount()
		act(() => hook.value().take())
		await waitFor(() => expect(toast()).toBe("Rencananya baru saja berubah"))
		expect(calls).toEqual(["minta", "reject"])
		expect(onTaken).not.toHaveBeenCalled()
	})

	it("memberi tahu saat server gagal", async () => {
		serve(PLAN)
		apiServer.use(http.post("/api/production/plan", () => HttpResponse.error()))
		const { hook } = await mount()
		act(() => hook.value().take())
		await waitFor(() => expect(toast()).toBe("Rencana belum tersimpan"))
	})
})

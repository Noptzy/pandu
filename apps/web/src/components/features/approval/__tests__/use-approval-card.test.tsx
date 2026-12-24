import { act, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import type { Approval } from "@web/libs/api"
import { APPROVAL } from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { delay, HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useApprovalCard } from "../use-approval-card.ts"

setupApiServer()
beforeEach(clearToasts)

function serve() {
	const calls: string[] = []
	apiServer.use(
		http.post("/api/approvals/:id/:decision", async ({ params }) => {
			await delay(80)
			calls.push(String(params.decision))
			const status = params.decision === "approve" ? "approved" : "rejected"
			return HttpResponse.json({ data: { ...APPROVAL, status } })
		}),
	)
	return calls
}

const mount = (approval: Approval, onDecided = vi.fn()) =>
	mountHook(
		() => useApprovalCard(approval, { onDecided, announces: true }),
		createTestQueryClient(),
	)

describe("useApprovalCard", { timeout: 20_000 }, () => {
	it("mengirim satu keputusan walau ditekan dua kali", async () => {
		const calls = serve()
		const onDecided = vi.fn()
		const hook = await mount(APPROVAL, onDecided)
		act(() => hook.value().approve())
		await waitFor(() => expect(hook.value().isApproving).toBe(true))
		act(() => hook.value().approve())
		act(() => hook.value().reject())
		await waitFor(() => expect(onDecided).toHaveBeenCalledOnce())
		expect(calls).toEqual(["approve"])
		await waitFor(() => expect(hook.value().status).toBe("approved"))
		expect(hook.value().outcome).not.toBeNull()
	})

	it("tetap menunggu saat server gagal", async () => {
		apiServer.use(http.post("/api/approvals/:id/:decision", () => HttpResponse.error()))
		const hook = await mount(APPROVAL)
		act(() => hook.value().reject())
		await waitFor(() => expect(toastStore.get().items[0]?.kind).toBe("danger"))
		expect(hook.value()).toMatchObject({ status: "pending", outcome: null, isBusy: false })
	})

	it("hanya merinci baris yang akan dihapus", async () => {
		const hook = await mount(APPROVAL)
		expect(hook.value().details).toEqual([])
		const gate = await mount({ ...APPROVAL, kind: "delete_duplicate_sales" })
		expect(gate.value().details).toHaveLength(1)
	})
})

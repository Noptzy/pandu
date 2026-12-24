import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { REMOVAL_APPROVAL, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { ignoreDuplicates } from "../../_stores/duplicate-store.ts"
import { useDuplicateGate } from "../use-duplicate-gate.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => {
	clearToasts()
	ignoreDuplicates(0)
	apiServer.use(http.get("/api/approvals", () => HttpResponse.json({ data: [] })))
})

const duplicates = (count: number) =>
	http.get("/api/sales/duplicates", () =>
		HttpResponse.json({ data: { count, rows: count ? [sale()] : [] } }),
	)

const mount = () => mountHook(useDuplicateGate, createTestQueryClient())

async function found() {
	const hook = await mount()
	await waitFor(() => expect(hook.value().gate?.title).toBe("Hapus 2 baris penjualan ganda?"))
	return hook
}

describe("useDuplicateGate", () => {
	it("bersih bila tidak ada baris ganda", async () => {
		apiServer.use(duplicates(0))
		const hook = await mount()
		await waitFor(() => expect(hook.value().isClean).toBe(true))
		expect(hook.value().gate).toBeNull()
	})

	it("menghapus hanya setelah ditekan, lewat izin yang tercatat", async () => {
		const calls: string[] = []
		apiServer.use(
			duplicates(2),
			http.post("/api/sales/duplicates/removal-request", () => {
				calls.push("minta")
				return HttpResponse.json({ data: REMOVAL_APPROVAL }, { status: 201 })
			}),
			http.post("/api/approvals/:id/approve", () => {
				calls.push("izin")
				return HttpResponse.json({ data: { ...REMOVAL_APPROVAL, status: "approved" } })
			}),
		)
		const hook = await found()
		expect(calls).toEqual([])
		act(() => hook.value().remove())
		await waitFor(() => expect(toastStore.get().items[0]?.title).toBe("2 baris ganda dihapus"))
		expect(calls).toEqual(["minta", "izin"])
	})

	it("menutup kartu saat dibiarkan tanpa menghapus apa pun", async () => {
		apiServer.use(duplicates(2))
		const hook = await found()
		act(() => hook.value().keep())
		expect(hook.value().gate).toBeNull()
		expect(toastStore.get().items[0]?.title).toBe("Baris ganda dibiarkan")
	})

	it("memberi tahu bila penghapusan gagal", async () => {
		apiServer.use(
			duplicates(2),
			http.post("/api/sales/duplicates/removal-request", () =>
				problemResponse({
					status: 422,
					code: "VALIDATION_FAILED",
					errors: [{ location: "body.saleIds", code: "NO_DUPLICATES", detail: "x" }],
				}),
			),
		)
		const hook = await found()
		act(() => hook.value().remove())
		await waitFor(() =>
			expect(toastStore.get().items[0]?.text).toContain("Tidak ada baris penjualan ganda"),
		)
	})

	it("menawarkan coba lagi saat gagal memeriksa", async () => {
		apiServer.use(
			http.get("/api/sales/duplicates", () =>
				problemResponse({ status: 500, code: "INTERNAL_ERROR" }),
			),
		)
		const hook = await mount()
		await waitFor(() => expect(hook.value().hasFailed).toBe(true), { timeout: 5000 })
		apiServer.use(duplicates(0))
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().isClean).toBe(true))
	})
})

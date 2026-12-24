import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { IMPORT_PREVIEW } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useSalesImport } from "../use-sales-import.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => clearToasts())

const CSV = () => new File(["tanggal,produk,jumlah,pendapatan"], "jual.csv")
const rejected = (path: string, code: string, status = 422) =>
	http.post(path, () =>
		problemResponse({
			status,
			code: "VALIDATION_FAILED",
			errors: [{ location: "body.token", code, detail: "rincian server" }],
		}),
	)

const preview = () =>
	http.post("/api/sales/import/preview", () => HttpResponse.json({ data: IMPORT_PREVIEW }))

async function mountWithPreview() {
	apiServer.use(preview())
	const hook = await mountHook(useSalesImport, createTestQueryClient())
	act(() => hook.value().pick(CSV()))
	await waitFor(() => expect(hook.value().view).not.toBeNull())
	return hook
}

describe("useSalesImport", () => {
	it("menolak file yang salah tanpa memanggil server", async () => {
		const hook = await mountHook(useSalesImport, createTestQueryClient())
		act(() => hook.value().pick(new File(["x"], "foto.png")))
		expect(hook.value().problem).toContain("CSV atau Excel")
		expect(hook.value().view).toBeNull()
	})

	it("menampilkan pratinjau lalu bisa dibatalkan", async () => {
		const hook = await mountWithPreview()
		expect(hook.value().view?.saveLabel).toBe("Simpan 1 baris")
		act(() => hook.value().cancel())
		await waitFor(() => expect(hook.value().view).toBeNull())
	})

	it("menyimpan lalu menutup pratinjau", async () => {
		const hook = await mountWithPreview()
		apiServer.use(
			http.post("/api/sales/import", () => HttpResponse.json({ data: { imported: 1 } })),
		)
		act(() => hook.value().save())
		await waitFor(() => expect(hook.value().view).toBeNull())
		expect(toastStore.get().items[0]?.title).toBe("1 baris penjualan disimpan")
	})

	it("menjelaskan file yang ditolak server dengan bahasa sendiri", async () => {
		apiServer.use(rejected("/api/sales/import/preview", "COLUMNS_MISSING"))
		const hook = await mountHook(useSalesImport, createTestQueryClient())
		act(() => hook.value().pick(CSV()))
		await waitFor(() => expect(hook.value().problem).toContain("Baris pertama"))
		expect(hook.value().problem).not.toContain("rincian server")
	})

	it("meminta pilih ulang saat pratinjau kedaluwarsa", async () => {
		const hook = await mountWithPreview()
		apiServer.use(rejected("/api/sales/import", "IMPORT_TOKEN_INVALID"))
		act(() => hook.value().save())
		await waitFor(() => expect(hook.value().view).toBeNull())
		expect(hook.value().problem).toContain("Pilih filenya lagi")
	})

	it("mempertahankan pratinjau saat server sedang bermasalah", async () => {
		const hook = await mountWithPreview()
		apiServer.use(
			http.post("/api/sales/import", () => problemResponse({ status: 503, code: "UNAVAILABLE" })),
		)
		act(() => hook.value().save())
		await waitFor(() => expect(toastStore.get().items[0]?.kind).toBe("danger"))
		expect(hook.value().view).not.toBeNull()
	})
})

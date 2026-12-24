import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useSampleCsv } from "../use-sample-csv.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => {
	clearToasts()
	URL.createObjectURL = vi.fn(() => "blob:contoh")
	URL.revokeObjectURL = vi.fn()
	vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => undefined)
})
afterEach(() => vi.restoreAllMocks())

const run = async () => {
	const hook = await mountHook(useSampleCsv, createTestQueryClient())
	act(() => hook.value().download())
	await waitFor(() => expect(toastStore.get().items).toHaveLength(1), { timeout: 5000 })
	return toastStore.get().items[0]
}

describe("useSampleCsv", () => {
	it("mengunduh contoh dengan nama menu sendiri", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([menuItem()]))))
		const toast = await run()
		expect(toast?.text).toContain("Ganti isinya")
		expect(URL.createObjectURL).toHaveBeenCalledOnce()
	})

	it("mengingatkan untuk mengisi menu", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([]))))
		expect((await run())?.text).toContain("daftar menu")
	})

	it("tidak mengunduh saat menu gagal dimuat", async () => {
		apiServer.use(
			http.get("/api/menu", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		expect((await run())?.kind).toBe("danger")
		expect(URL.createObjectURL).not.toHaveBeenCalled()
	})
})

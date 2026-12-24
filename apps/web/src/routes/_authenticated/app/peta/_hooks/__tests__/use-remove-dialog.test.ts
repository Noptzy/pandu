import { act, renderHook, waitFor } from "@testing-library/react"
import { clearToasts, useToasts } from "@web/components/ui"
import {
	failWith,
	mockDashboardApi,
	resetDashboard,
} from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import {
	dashboardActions,
	dashboardStore,
} from "@web/routes/_authenticated/app/peta/_stores/dashboard-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { beforeEach, describe, expect, it } from "vitest"
import { useRemoveDialog } from "../use-remove-dialog.ts"

setupApiServer()

beforeEach(() => {
	resetDashboard()
	clearToasts()
})

function setup() {
	const api = mockDashboardApi()
	const hook = renderHook(() => ({ dialog: useRemoveDialog(), toasts: useToasts().items }), {
		wrapper: queryWrapper(createTestQueryClient()),
	})
	act(() => dashboardActions.askRemoval({ id: "w-1", areaName: "Coblong" }))
	return { api, ...hook }
}

describe("useRemoveDialog", () => {
	it("menanyakan nama area yang akan dihapus", () => {
		const { result } = setup()
		expect(result.current.dialog).toMatchObject({
			isOpen: true,
			title: "Hapus Coblong dari incaran?",
		})
	})

	it("membatalkan tanpa memanggil server", () => {
		const { result, api } = setup()
		act(() => result.current.dialog.onOpenChange(false))
		act(() => result.current.dialog.confirm())
		expect(result.current.dialog.isOpen).toBe(false)
		expect(api.removed).toEqual([])
	})

	it("menghapus setelah konfirmasi lalu menutup dialog", async () => {
		const { result, api } = setup()
		act(() => result.current.dialog.confirm())
		await waitFor(() => expect(result.current.dialog.isOpen).toBe(false))
		expect(api.removed).toEqual(["w-1"])
		expect(result.current.toasts[0]?.title).toBe("Coblong dihapus dari incaran")
	})

	it("menutup dialog saat area sudah hilang lebih dulu", async () => {
		const { result } = setup()
		failWith("delete", "/api/watchlist/:id", 404)
		act(() => result.current.dialog.confirm())
		await waitFor(() => expect(result.current.dialog.isOpen).toBe(false))
		expect(result.current.toasts[0]).toMatchObject({ kind: "info" })
	})

	it("membiarkan dialog terbuka agar bisa dicoba lagi saat server gagal", async () => {
		const { result } = setup()
		failWith("delete", "/api/watchlist/:id", 500)
		act(() => result.current.dialog.confirm())
		await waitFor(() => expect(result.current.toasts).toHaveLength(1))
		expect(result.current.toasts[0]).toMatchObject({ title: "Belum bisa dihapus" })
		expect(dashboardStore.get().removal).not.toBeNull()
	})
})

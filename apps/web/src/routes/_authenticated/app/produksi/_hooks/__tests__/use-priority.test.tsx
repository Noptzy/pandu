import { act, waitFor } from "@testing-library/react"
import {
	makePriority,
	mockPriority,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockNetworkFailure } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import type { MouseEvent } from "react"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { usePriority } from "../use-priority.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

async function mounted() {
	const hook = await mountHook(usePriority, createTestQueryClient())
	await waitFor(() => expect(hook.value().isLoading).toBe(false))
	return hook
}

const opened = (rows: { isOpen: boolean }[]) => rows.map((row) => row.isOpen)

function clickOn(target: Element) {
	return { target } as unknown as MouseEvent<HTMLElement>
}

describe("usePriority", { timeout: 20_000 }, () => {
	beforeEach(() => resetRouteApi())

	it("memberi judul tanggal, jumlah porsi, dan keterangan bobot", async () => {
		mockPriority()
		const hook = await mounted()
		expect(hook.value().title).toBe("Jumat, 25 Desember: 71 porsi")
		expect(hook.value().description).toContain("Bobot fokus terlaris, dari 30 hari penjualan")
		expect(opened(hook.value().rows)).toEqual([false, false, false])
		expect(hook.value()).toMatchObject({ hasTable: true, isEmpty: false, hasNoSales: false })
	})

	it("membuka dan menutup baris", async () => {
		mockPriority()
		const hook = await mounted()
		act(() => hook.value().toggle("id-Es Kopi Susu"))
		act(() => hook.value().toggle("id-Dimsum Ayam"))
		expect(opened(hook.value().rows)).toEqual([true, false, true])
		act(() => hook.value().toggle("id-Dimsum Ayam"))
		expect(opened(hook.value().rows)).toEqual([true, false, false])
	})

	it("tidak membalik dua kali bila klik berasal dari tombol di baris", async () => {
		mockPriority()
		const hook = await mounted()
		const button = document.createElement("button")
		act(() => hook.value().toggleFromRow("id-Rice Bowl Ayam", clickOn(button)))
		expect(opened(hook.value().rows)).toEqual([false, false, false])
		const cell = document.createElement("td")
		act(() => hook.value().toggleFromRow("id-Rice Bowl Ayam", clickOn(cell)))
		expect(opened(hook.value().rows)).toEqual([false, true, false])
	})

	it("membedakan menu kosong dan penjualan kosong", async () => {
		mockPriority(makePriority({ items: [] }))
		const empty = await mounted()
		expect(empty.value()).toMatchObject({ isEmpty: true, hasTable: false, hasNoSales: false })
		mockPriority(makePriority({ salesRows: 0 }))
		act(() => empty.value().retry())
		await waitFor(() => expect(empty.value().hasNoSales).toBe(true))
	})

	it("menyatakan gagal tanpa teks mentah server", async () => {
		mockNetworkFailure("get", "/api/production/priority")
		const hook = await mountHook(usePriority, createTestQueryClient())
		await waitFor(() => expect(hook.value().failure).not.toBeNull(), { timeout: 10_000 })
		expect(hook.value().failure?.text).toContain("Koneksi ke server terputus")
		expect(hook.value().hasTable).toBe(false)
	})

	it("pindah ke tab yang diminta", async () => {
		mockPriority()
		const hook = await mounted()
		hook.value().openWeights()
		hook.value().openSales()
		hook.value().openMenu()
		expect(routeApiState.navigate.mock.calls.map(([call]) => call.search.tab)).toEqual([
			"bobot",
			"penjualan",
			"menu",
		])
	})
})

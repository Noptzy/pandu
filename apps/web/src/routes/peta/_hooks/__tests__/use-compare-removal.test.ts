import { act, renderHook, waitFor } from "@testing-library/react"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useCompare } from "../use-compare.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
})

afterEach(() => {
	document.body.replaceChildren()
})

function pick(...ids: number[]) {
	for (const id of ids) mapActions.toggleCompare(id)
	mapActions.showCompare()
}

function setup() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useCompare(), { wrapper })
}

function addTarget(name: string) {
	const node = document.createElement("button")
	node.setAttribute("data-focus-target", name)
	document.body.append(node)
	return node
}

describe("useCompare saat satu kecamatan dikeluarkan", () => {
	it("tetap menampilkan tabel lama tanpa kolom yang dikeluarkan sampai data baru tiba", async () => {
		mockCompare({ delayMs: 80 })
		pick(1, 2, 3)
		const { result } = setup()
		await waitFor(() => expect(result.current.view).not.toBeNull(), { timeout: 3000 })
		expect(result.current.view?.columns).toHaveLength(3)
		act(() => result.current.remove(2))
		expect(result.current.isLoading).toBe(false)
		expect(result.current.view?.columns.map((column) => column.id)).toEqual([1, 3])
		expect(result.current.view?.summary).toBeNull()
		await waitFor(() => expect(result.current.view?.summary).not.toBeNull(), { timeout: 3000 })
		expect(result.current.view?.columns.map((column) => column.letter)).toEqual(["A", "B"])
	})

	it("memindahkan fokus ke tombol kolom tetangga sebelum kolom dikeluarkan", async () => {
		mockCompare()
		pick(1, 2, 3)
		const { result } = setup()
		const neighbor = addTarget("remove-3")
		act(() => result.current.remove(2))
		expect(document.activeElement).toBe(neighbor)
		expect(mapStore.get().compareIds).toEqual([1, 3])
	})

	it("memilih kolom sebelumnya bila yang dikeluarkan kolom terakhir", () => {
		mockCompare()
		pick(1, 2, 3)
		const { result } = setup()
		const neighbor = addTarget("remove-2")
		act(() => result.current.remove(3))
		expect(document.activeElement).toBe(neighbor)
	})

	it("memindahkan fokus ke bilah bandingkan saat perbandingan menciut hingga satu kecamatan", async () => {
		mockCompare()
		pick(1, 2)
		const { result } = setup()
		act(() => result.current.remove(1))
		expect(mapStore.get().panelView).toBe("detail")
		const bar = addTarget("compare-bar")
		await waitFor(() => expect(bar).toHaveFocus())
	})

	it("tidak error bila tombol tetangga tidak ada di halaman", () => {
		mockCompare()
		pick(1, 2, 3)
		const { result } = setup()
		expect(() => act(() => result.current.remove(2))).not.toThrow()
	})
})

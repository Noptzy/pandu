import { act, renderHook } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { useCompareToggle } from "../use-compare-toggle.ts"

beforeEach(() => {
	mapActions.reset()
	clearToasts()
})

describe("useCompareToggle", () => {
	it("menambah lalu mengeluarkan kecamatan dan melaporkan statusnya", () => {
		const { result } = renderHook(() => useCompareToggle(4))
		expect(result.current.isCompared).toBe(false)
		act(() => result.current.toggle())
		expect(result.current.isCompared).toBe(true)
		expect(mapStore.get().compareIds).toEqual([4])
		act(() => result.current.toggle())
		expect(result.current.isCompared).toBe(false)
	})

	it("menolak kecamatan keempat dengan toast ramah dan tanpa mengubah pilihan", () => {
		for (const id of [1, 2, 3]) mapActions.toggleCompare(id)
		const { result } = renderHook(() => useCompareToggle(4))
		act(() => result.current.toggle())
		expect(mapStore.get().compareIds).toEqual([1, 2, 3])
		expect(toastStore.get().items).toHaveLength(1)
		expect(toastStore.get().items[0]).toMatchObject({
			kind: "info",
			title: "Maksimal 3 kecamatan",
			text: "Keluarkan salah satu dulu, lalu tambahkan kecamatan yang lain.",
		})
	})

	it("tetap bisa mengeluarkan kecamatan saat sudah penuh tiga tanpa toast", () => {
		for (const id of [1, 2, 3]) mapActions.toggleCompare(id)
		const { result } = renderHook(() => useCompareToggle(2))
		act(() => result.current.toggle())
		expect(mapStore.get().compareIds).toEqual([1, 3])
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("mengenali nomor 0 sebagai kecamatan yang sah", () => {
		const { result } = renderHook(() => useCompareToggle(0))
		act(() => result.current.toggle())
		expect(result.current.isCompared).toBe(true)
	})
})

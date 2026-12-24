import { act, fireEvent, renderHook } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { usePetaPage } from "../use-peta-page.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

describe("usePetaPage", () => {
	it("memberi laci profil dari alamat", () => {
		resetRouteApi({ mode: "makan", area: 5 })
		const { result } = renderHook(() => usePetaPage())
		expect(result.current.methodProfile).toBe("makan")
	})

	it("membuka dan menutup laci Cara menilai", () => {
		const { result } = renderHook(() => usePetaPage())
		expect(result.current.methodOpen).toBe(false)
		act(() => result.current.setMethodOpen(true))
		expect(result.current.methodOpen).toBe(true)
		act(() => result.current.setMethodOpen(false))
		expect(result.current.methodOpen).toBe(false)
	})

	it("memberi laci profil kopi bila alamat langsung berisi kepadatan", () => {
		resetRouteApi({ mode: "sebaran" })
		const { result } = renderHook(() => usePetaPage())
		expect(result.current.methodProfile).toBe("kopi")
	})

	it("memberi laci profil yang diingat bila alamat berisi kepadatan", () => {
		mapActions.rememberProfile("makan")
		resetRouteApi({ mode: "sebaran" })
		const { result } = renderHook(() => usePetaPage())
		expect(result.current.methodProfile).toBe("makan")
	})
})

describe("usePetaPage menutup pilihan dengan Esc", () => {
	function press(target: Element = document.body, init: KeyboardEventInit = {}) {
		fireEvent.keyDown(target, { key: "Escape", ...init })
	}

	it("menghapus kecamatan dari alamat saat Esc ditekan dan ada rincian terbuka", () => {
		resetRouteApi({ area: 4 })
		renderHook(() => usePetaPage())
		press()
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({ area: 4 })).toEqual({
			area: undefined,
		})
	})

	it("menutup perbandingan saat Esc ditekan", () => {
		mapActions.toggleCompare(1)
		mapActions.toggleCompare(2)
		mapActions.showCompare()
		renderHook(() => usePetaPage())
		press()
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("menutup rincian untuk nomor 0 juga", () => {
		resetRouteApi({ area: 0 })
		renderHook(() => usePetaPage())
		press()
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
	})

	it("tidak melakukan apa pun bila tidak ada yang terbuka", () => {
		renderHook(() => usePetaPage())
		press()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("mengabaikan tombol lain", () => {
		resetRouteApi({ area: 4 })
		renderHook(() => usePetaPage())
		fireEvent.keyDown(document.body, { key: "Enter" })
		fireEvent.keyDown(document.body, { key: "a" })
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("mengabaikan Esc yang sudah dipakai lapisan lain, misalnya popover", () => {
		resetRouteApi({ area: 4 })
		renderHook(() => usePetaPage())
		const event = new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true })
		event.preventDefault()
		document.body.dispatchEvent(event)
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("mengabaikan Esc saat mengetik di kolom isian", () => {
		resetRouteApi({ area: 4 })
		renderHook(() => usePetaPage())
		const input = document.createElement("input")
		document.body.append(input)
		press(input)
		input.remove()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})

	it("berhenti mendengar setelah dilepas", () => {
		resetRouteApi({ area: 4 })
		const view = renderHook(() => usePetaPage())
		view.unmount()
		press()
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})

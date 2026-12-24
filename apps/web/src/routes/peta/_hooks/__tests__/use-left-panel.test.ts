import { act, renderHook } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { useLeftPanel } from "../use-left-panel.ts"

beforeEach(() => mapActions.reset())

describe("useLeftPanel", () => {
	it("membuka daftar kecamatan dan bisa pindah ke asisten", () => {
		const { result } = renderHook(() => useLeftPanel())
		expect(result.current.title).toBe("Daftar kecamatan")
		expect(result.current.tab).toBe("jelajah")
		act(() => result.current.setTab("asisten"))
		expect(result.current.tab).toBe("asisten")
		act(() => result.current.setTab("tidak-dikenal"))
		expect(result.current.tab).toBe("jelajah")
	})

	it("memperbesar dan memperkecil lembar daftar dengan label yang berganti", () => {
		const { result } = renderHook(() => useLeftPanel())
		expect(result.current.toggleLabel).toBe("Perbesar panel")
		act(() => result.current.toggle())
		expect(result.current.expanded).toBe(true)
		expect(result.current.toggleLabel).toBe("Perkecil panel")
		act(() => result.current.toggle())
		expect(result.current.expanded).toBe(false)
	})
})

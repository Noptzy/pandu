import { renderHook } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useExplainCompare } from "../use-explain-compare.ts"

const assistant = vi.hoisted(() => ({ busy: false, send: vi.fn(() => true) }))

vi.mock("@web/components/features/assistant", () => ({ useAssistant: () => assistant }))

beforeEach(() => {
	mapActions.reset()
	for (const id of [11, 18]) mapActions.toggleCompare(id)
	mapActions.showCompare()
	assistant.busy = false
	assistant.send.mockReset().mockReturnValue(true)
})

afterEach(() => vi.unstubAllGlobals())

function explain(names: readonly string[]) {
	const { result } = renderHook(() => useExplainCompare(names, "kopi"))
	result.current.explain()
	return result.current
}

describe("useExplainCompare", () => {
	it("mengirim pertanyaan lalu membuka tab asisten", () => {
		explain(["Coblong", "Regol"])
		expect(assistant.send).toHaveBeenCalledWith(
			"Jelaskan perbandingan Coblong dan Regol untuk kedai kopi",
		)
		expect(mapStore.get().tab).toBe("asisten")
		expect(mapStore.get().panelView).toBe("compare")
	})

	it("menutup kartu banding di ponsel agar percakapan terlihat", () => {
		vi.stubGlobal("innerWidth", 375)
		explain(["Coblong", "Regol"])
		expect(mapStore.get().panelView).toBe("detail")
	})

	it("tidak pindah tab bila asisten menolak kiriman", () => {
		assistant.send.mockReturnValue(false)
		explain(["Coblong", "Regol"])
		expect(mapStore.get().tab).toBe("jelajah")
	})

	it("mati saat asisten sibuk atau belum ada kolom", () => {
		expect(explain([]).disabled).toBe(true)
		assistant.busy = true
		expect(explain(["Coblong", "Regol"]).disabled).toBe(true)
	})
})

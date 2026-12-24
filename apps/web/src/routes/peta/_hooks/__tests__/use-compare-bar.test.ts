import { act, renderHook, waitFor } from "@testing-library/react"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { useCompareBar } from "../use-compare-bar.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

afterEach(() => {
	document.body.replaceChildren()
})

function setup() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useCompareBar(), { wrapper })
}

describe("useCompareBar", () => {
	it("tersembunyi saat kosong", () => {
		const { result } = setup()
		expect(result.current.visible).toBe(false)
		expect(result.current.chips).toEqual([])
		expect(result.current.canOpen).toBe(false)
	})

	it("menampilkan satu pilihan dengan ajakan menambah", () => {
		const { result } = setup()
		act(() => mapActions.toggleCompare(11))
		expect(result.current).toMatchObject({
			visible: true,
			canOpen: false,
			hint: "Pilih 1 atau 2 lagi",
		})
		expect(result.current.chips[0]).toMatchObject({ letter: "A", name: "Coblong" })
	})

	it("bisa dibuka dari dua pilihan dan tanpa ajakan", () => {
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(11)
			mapActions.toggleCompare(18)
		})
		expect(result.current).toMatchObject({
			canOpen: true,
			hint: null,
			openLabel: "Lihat perbandingan",
		})
		act(() => result.current.open())
		expect(mapStore.get().panelView).toBe("compare")
		expect(result.current.visible).toBe(false)
	})

	it("memindahkan fokus ke kartu perbandingan setelah Lihat perbandingan", async () => {
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(11)
			mapActions.toggleCompare(18)
		})
		act(() => result.current.open())
		const heading = document.createElement("h2")
		heading.tabIndex = -1
		heading.setAttribute("data-focus-target", "card")
		document.body.append(heading)
		await waitFor(() => expect(heading).toHaveFocus())
	})

	it("memberi huruf tiap kecamatan dan mengosongkan semua", () => {
		const { result } = setup()
		act(() => {
			for (const id of [11, 18, 20]) mapActions.toggleCompare(id)
		})
		expect(result.current.chips.map((chip) => chip.letter)).toEqual(["A", "B", "C"])
		act(() => result.current.clear())
		expect(result.current.visible).toBe(false)
	})

	it("memberi sasaran fokus pada bilah dan tiap chip", () => {
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(0)
			mapActions.toggleCompare(18)
		})
		expect(result.current.focusTarget).toBe("compare-bar")
		expect(result.current.chips.map((chip) => chip.removeTarget)).toEqual(["remove-0", "remove-18"])
	})

	it("muncul lagi saat perbandingan dibuka lalu dikurangi hingga satu", () => {
		const { result } = setup()
		act(() => {
			mapActions.toggleCompare(11)
			mapActions.toggleCompare(18)
			mapActions.showCompare()
			mapActions.toggleCompare(18)
		})
		expect(result.current.visible).toBe(true)
		expect(mapStore.get().panelView).toBe("detail")
	})
})

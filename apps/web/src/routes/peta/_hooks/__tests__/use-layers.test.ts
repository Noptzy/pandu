import { act, renderHook } from "@testing-library/react"
import { layerActions, layersStore } from "@web/routes/peta/_stores/layers-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { useLayers } from "../use-layers.ts"

beforeEach(() => layerActions.reset())

function setup() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useLayers(), { wrapper })
}

describe("useLayers", () => {
	it("menyusun dua kelompok dengan jumlah titik dari data peta", () => {
		const { result } = setup()
		expect(result.current.trigger).toBe("Lapisan peta")
		expect(result.current.groups.map((group) => group.title)).toEqual([
			"Titik usaha F&B",
			"Penarik keramaian",
		])
		const rows = result.current.groups.flatMap((group) => group.rows)
		expect(rows.find((row) => row.key === "kafe")?.count).toBe("1")
		expect(rows.find((row) => row.key === "kudapan")?.count).toBe("0")
	})

	it("mengubah lapisan lewat toggle dan memperbarui status centang", () => {
		const { result } = setup()
		act(() => result.current.toggle("kampus", true))
		expect(layersStore.get().kampus).toBe(true)
		const rows = result.current.groups.flatMap((group) => group.rows)
		expect(rows.find((row) => row.key === "kampus")?.selected).toBe(true)
	})
})

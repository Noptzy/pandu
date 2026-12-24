import { renderHook } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMapLegend } from "../use-map-legend.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

describe("useMapLegend", () => {
	it("memberi lima tingkat warna dan nama wilayah", () => {
		const { result } = renderHook(() => useMapLegend())
		expect(result.current.ramps).toEqual([0, 1, 2, 3, 4])
		expect(result.current.label).toBe("Keterangan warna peta")
	})

	it("mengikuti ketiga mode", () => {
		const { result, rerender } = renderHook(() => useMapLegend())
		expect(result.current.title).toBe("Skor kedai kopi")
		resetRouteApi({ mode: "makan" })
		rerender()
		expect(result.current.title).toBe("Skor warung makan")
		resetRouteApi({ mode: "sebaran" })
		rerender()
		expect(result.current).toMatchObject({
			title: "Kepadatan usaha F&B",
			low: "Paling jarang",
			high: "Paling padat",
		})
	})
})

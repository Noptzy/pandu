import { DEFAULT_LAYERS } from "@web/components/features/map"
import { describe, expect, it } from "vitest"
import { LAYER_GROUPS, LAYERS_COPY } from "../layer-items.ts"

describe("LAYER_GROUPS", () => {
	it("mencakup semua lapisan yang dikenal peta, masing-masing sekali", () => {
		const keys = LAYER_GROUPS.flatMap((group) => group.items.map((item) => item.key)).sort()
		expect(keys).toEqual(Object.keys(DEFAULT_LAYERS).sort())
	})

	it("memisahkan titik usaha dari penarik keramaian", () => {
		expect(LAYER_GROUPS.map((group) => group.title)).toEqual([
			"Titik usaha F&B",
			"Penarik keramaian",
		])
		expect(LAYER_GROUPS[0]?.items.map((item) => item.label)).toEqual([
			"Kafe",
			"Restoran",
			"Kedai camilan",
		])
	})

	it("memberi penanda cincin pada semua penarik keramaian", () => {
		expect(LAYER_GROUPS[1]?.items.every((item) => item.swatch === "ring")).toBe(true)
	})

	it("menamai tombol dan panel", () => {
		expect(LAYERS_COPY.trigger).toBe("Lapisan peta")
		expect(LAYERS_COPY.panelLabel.length).toBeGreaterThan(0)
	})
})

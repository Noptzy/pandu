import { describe, expect, it } from "vitest"
import { dashboardSuggestions, mapSuggestions } from "../suggestions.ts"

describe("suggestions", () => {
	it("menawarkan produksi hanya kepada yang sudah berjualan", () => {
		expect(dashboardSuggestions(true)).toContain("Susun produksi besok")
		expect(dashboardSuggestions(false)).not.toContain("Susun produksi besok")
	})

	it("menyebut kecamatan teratas dan tetap terbaca saat belum diketahui", () => {
		expect(mapSuggestions("Kiaracondong")).toContain("Kenapa Kiaracondong skornya paling tinggi?")
		expect(mapSuggestions(null)).toContain("Kenapa kecamatan teratas skornya paling tinggi?")
	})
})

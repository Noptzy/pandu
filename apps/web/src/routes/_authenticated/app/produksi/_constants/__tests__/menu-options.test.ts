import { describe, expect, it } from "vitest"
import { asCategory, asUnit, CATEGORY_FILTERS, unitIcon } from "../menu-options.ts"

describe("pilihan menu", () => {
	it("mengenali nilai yang sah", () => {
		expect(asCategory("camilan")).toBe("camilan")
		expect(asUnit("pcs")).toBe("pcs")
		expect(unitIcon("gelas")).toBe("cup")
	})

	it("memakai cadangan untuk nilai asing", () => {
		expect(asCategory("")).toBe("lainnya")
		expect(asUnit("kg")).toBe("porsi")
		expect(unitIcon("kg")).toBe("bowl")
	})

	it("menaruh Semua di depan filter kategori", () => {
		expect(CATEGORY_FILTERS[0]).toEqual({ id: "semua", label: "Semua" })
		expect(CATEGORY_FILTERS).toHaveLength(5)
	})
})

import { describe, expect, it } from "vitest"
import { asTab, productionSearchSchema, TAB_ITEMS } from "../search.ts"

describe("pencarian halaman produksi", () => {
	it("menerima tab yang dikenal", () => {
		for (const item of TAB_ITEMS) {
			expect(productionSearchSchema.parse({ tab: item.id }).tab).toBe(item.id)
		}
	})

	it("membuang nilai rusak tanpa gagal", () => {
		const parsed = productionSearchSchema.parse({
			tab: "rahasia",
			q: "a",
			kategori: 7,
			urut: "acak",
			halaman: -3,
		})
		expect(Object.values(parsed).every((value) => value === undefined)).toBe(true)
	})

	it("kembali ke prioritas untuk tab tidak dikenal", () => {
		expect(asTab("bobot")).toBe("bobot")
		expect(asTab("x")).toBe("prioritas")
	})
})

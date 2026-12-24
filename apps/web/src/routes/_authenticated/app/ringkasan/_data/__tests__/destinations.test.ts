import { dashboardSearchSchema } from "@web/routes/_authenticated/app/peta/_schema/dashboard-search.ts"
import { productionSearchSchema } from "@web/routes/_authenticated/app/produksi/_schema/search.ts"
import { describe, expect, it } from "vitest"
import { DESTINATIONS } from "../destinations.ts"

describe("tujuan tautan Beranda", () => {
	it("memakai tab Peta yang dikenal halaman Peta", () => {
		for (const key of ["incaran", "banding"] as const) {
			const { search } = DESTINATIONS[key]
			expect(dashboardSearchSchema.parse(search).tab).toBe(search.tab)
		}
	})

	it("memakai tab Produksi yang dikenal halaman Produksi", () => {
		for (const key of ["menu", "penjualan"] as const) {
			const { search } = DESTINATIONS[key]
			expect(productionSearchSchema.parse(search).tab).toBe(search.tab)
		}
	})

	it("mengarah ke halaman di bawah /app", () => {
		for (const target of Object.values(DESTINATIONS)) expect(target.to).toMatch(/^\/app\//)
	})
})

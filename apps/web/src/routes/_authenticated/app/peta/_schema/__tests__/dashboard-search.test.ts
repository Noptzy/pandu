import { describe, expect, it } from "vitest"
import { dashboardSearchSchema } from "../dashboard-search.ts"

describe("dashboardSearchSchema", () => {
	it("menerima area, jenis usaha, dan tab yang dikenal", () => {
		const search = { area: 12, mode: "makan", tab: "incaran" }
		expect(dashboardSearchSchema.parse(search)).toEqual(search)
	})

	it("mengabaikan nilai rusak tanpa melempar galat", () => {
		const parsed = dashboardSearchSchema.parse({ area: -1, mode: "sebaran", tab: "x", tanya: 1 })
		expect(JSON.parse(JSON.stringify(parsed))).toEqual({})
	})

	it("menolak nomor kecamatan pecahan atau teks", () => {
		expect(dashboardSearchSchema.parse({ area: 1.5 }).area).toBeUndefined()
		expect(dashboardSearchSchema.parse({ area: "3" }).area).toBeUndefined()
	})
})

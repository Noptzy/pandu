import { describe, expect, it } from "vitest"
import { emptySale, saleSchema, suggestedRevenue, toSalePayload } from "../sale.ts"

const TODAY = "2026-12-24"
const VALID = { date: TODAY, menuItemId: "menu-1", quantity: "2", revenue: "0" }

const failedFields = (changes: Partial<typeof VALID>) =>
	saleSchema(TODAY)
		.safeParse({ ...VALID, ...changes })
		.error?.issues.map((issue) => issue.path[0]) ?? []

describe("saleSchema", () => {
	it("menerima hari ini dan pendapatan nol", () => {
		expect(failedFields({})).toEqual([])
	})

	it.each([
		["date", ""],
		["date", "2026-12-25"],
		["date", "1999-12-31"],
		["menuItemId", ""],
		["quantity", "0"],
		["quantity", "1000001"],
		["revenue", "-1"],
		["revenue", ""],
	] as const)("menolak %s berisi %s", (field, value) => {
		expect(failedFields({ [field]: value })).toContain(field)
	})
})

describe("bantuan formulir penjualan", () => {
	it("mulai dengan tanggal hari ini", () => {
		expect(emptySale(TODAY)).toEqual({ date: TODAY, menuItemId: "", quantity: "", revenue: "" })
	})

	it("menghitung pendapatan dari harga dan jumlah", () => {
		expect(suggestedRevenue(22000, "3")).toBe("66000")
		expect(suggestedRevenue(undefined, "3")).toBe("")
		expect(suggestedRevenue(22000, "tiga")).toBe("")
	})

	it("mengirim angka ke server", () => {
		expect(toSalePayload({ ...VALID, revenue: "44.000" })).toMatchObject({
			quantity: 2,
			revenue: 44000,
		})
	})
})

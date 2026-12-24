import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it } from "vitest"
import { menuFormValues, menuSchema, toMenuPayload } from "../menu.ts"

const VALID = { ...menuFormValues(null), name: "Seblak", price: "18000", cost: "7000", stock: "0" }

const failedFields = (values: unknown) =>
	menuSchema.safeParse(values).error?.issues.map((issue) => issue.path[0]) ?? []

describe("menuSchema", () => {
	it("menerima isian wajar dan modal yang sama dengan harga", () => {
		expect(menuSchema.safeParse(VALID).success).toBe(true)
		expect(menuSchema.safeParse({ ...VALID, cost: "18000" }).success).toBe(true)
	})

	it("menolak semua isian kosong", () => {
		expect(failedFields(menuFormValues(null))).toEqual(
			expect.arrayContaining(["name", "price", "cost", "stock"]),
		)
	})

	it.each([
		["name", " a "],
		["name", "a".repeat(81)],
		["price", "0"],
		["price", "-5"],
		["cost", "0"],
		["stock", "1,5"],
		["shelfLifeDays", "0"],
		["shelfLifeDays", "3651"],
	])("menolak %s berisi %s", (field, value) => {
		expect(failedFields({ ...VALID, [field]: value })).toContain(field)
	})

	it("menolak nama yang hanya spasi dan nama lewat 80 huruf", () => {
		for (const name of ["   ", "K".repeat(81)]) {
			expect(menuSchema.safeParse({ ...VALID, name }).success).toBe(false)
		}
		expect(menuSchema.safeParse({ ...VALID, name: "K".repeat(80) }).success).toBe(true)
	})

	it("menolak modal di atas harga jual", () => {
		expect(failedFields({ ...VALID, cost: "18001" })).toEqual(["cost"])
	})
})

describe("nilai awal dan payload", () => {
	it("mengisi formulir dari menu yang ada", () => {
		expect(menuFormValues(menuItem())).toMatchObject({ price: "22000", unit: "gelas" })
	})

	it("memakai cadangan untuk kategori dan satuan asing", () => {
		const values = menuFormValues(menuItem({ category: "x", unit: "y" }))
		expect(values).toMatchObject({ category: "lainnya", unit: "porsi" })
	})

	it("mengubah teks jadi angka dan memangkas nama", () => {
		const payload = toMenuPayload({ ...VALID, name: "  Seblak ", price: "18.000" })
		expect(payload).toMatchObject({ name: "Seblak", price: 18000, stock: 0, shelfLifeDays: 1 })
	})
})

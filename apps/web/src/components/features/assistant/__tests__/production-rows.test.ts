import { describe, expect, it } from "vitest"
import { toProductionRows } from "../production-rows.ts"
import { rowOf } from "./turn-samples.ts"

describe("toProductionRows", () => {
	it("menulis angka dengan pemisah ribuan Indonesia", () => {
		expect(toProductionRows([rowOf({ quantity: 1200 })])).toEqual([
			{ name: "Seblak", stock: "0", dailySales: "26", quantity: "1.200" },
		])
	})

	it("aman untuk daftar kosong", () => {
		expect(toProductionRows([])).toEqual([])
	})
})

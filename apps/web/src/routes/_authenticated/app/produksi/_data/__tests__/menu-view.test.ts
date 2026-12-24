import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it } from "vitest"
import { menuListQuery, toMenuRow } from "../menu-view.ts"

describe("menuListQuery", () => {
	it("urut paling laku di halaman pertama sebagai bawaan", () => {
		expect(menuListQuery({})).toMatchObject({
			sort: "dailySales",
			order: "desc",
			page: 1,
			pageSize: 10,
		})
	})

	it("meneruskan cari, kategori, urutan, dan halaman", () => {
		const query = menuListQuery({ q: "kopi", kategori: "minuman", urut: "nama", halaman: 3 })
		expect(query).toMatchObject({ search: "kopi", category: "minuman", sort: "name", page: 3 })
		expect(menuListQuery({ urut: "margin" }).sort).toBe("margin")
	})
})

describe("toMenuRow", () => {
	it("menyusun teks baris", () => {
		expect(toMenuRow(menuItem())).toMatchObject({
			category: "Minuman",
			price: "Rp22.000",
			margin: "61%",
			stock: "4 gelas",
			shelfLife: "1 hari",
		})
	})

	it("tahan terhadap kategori asing dan nol", () => {
		const row = toMenuRow(menuItem({ category: "?", stock: 0, dailySales: 0 }))
		expect(row).toMatchObject({ category: "Lainnya", stock: "0 gelas", dailySales: "0" })
	})
})

import { describe, expect, it } from "vitest"
import { buildPageNumbers } from "../page-numbers.ts"

const pages = (current: number, total: number) =>
	buildPageNumbers(current, total).map((item) => item.page)

describe("buildPageNumbers", () => {
	it("menampilkan semua halaman yang sedikit", () => {
		expect(pages(1, 4)).toEqual([1, 2, 3, 4])
	})

	it("kosong bila tidak ada halaman", () => {
		expect(pages(1, 0)).toEqual([])
	})

	it("menyingkat halaman yang banyak", () => {
		expect(pages(5, 1000)).toEqual([1, 2, null, 5, null, 999, 1000])
	})

	it("menandai halaman aktif", () => {
		expect(buildPageNumbers(2, 3)[1]).toMatchObject({ isCurrent: true, variant: "primary" })
	})
})

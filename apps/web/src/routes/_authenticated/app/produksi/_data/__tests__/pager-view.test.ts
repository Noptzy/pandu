import { describe, expect, it, vi } from "vitest"
import { toPagerProps } from "../pager-view.ts"

const META = {
	page: 2,
	pageSize: 10,
	totalPages: 3,
	totalItems: 23,
	isTotalExact: true,
	hasNext: true,
}

describe("toPagerProps", () => {
	it("meringkas baris yang tampil", () => {
		expect(toPagerProps(META, 10, "menu", vi.fn()).summary).toBe(
			"Menampilkan 11 sampai 20 dari 23 menu",
		)
	})

	it("jujur saat jumlah total dibatasi", () => {
		const meta = { ...META, totalItems: 10001, isTotalExact: false }
		expect(toPagerProps(meta, 10, "penjualan", vi.fn()).summary).toContain("lebih dari 10.000")
	})

	it("pindah halaman sebelum dan sesudah", () => {
		const goTo = vi.fn()
		const pager = toPagerProps(META, 10, "menu", goTo)
		pager.onPrevious()
		pager.onNext()
		pager.onPage(3)
		expect(goTo.mock.calls).toEqual([[1], [3], [3]])
	})
})

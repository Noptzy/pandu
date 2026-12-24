import { describe, expect, it } from "vitest"
import { comparePadding, homePadding, isWide, selectPadding } from "../map-padding.ts"

describe("isWide", () => {
	it("menganggap lebar di atas 900 piksel sebagai layar lebar", () => {
		expect(isWide(901)).toBe(true)
		expect(isWide(900)).toBe(false)
		expect(isWide(375)).toBe(false)
	})
})

describe("selectPadding", () => {
	it("menyisakan ruang kartu di kanan pada layar 1440", () => {
		expect(selectPadding(1440, 900)).toEqual({ top: 80, bottom: 80, left: 60, right: 440 })
	})

	it("memperkecil ruang kartu pada layar sempit agar peta tidak tertutup", () => {
		expect(selectPadding(920, 700)).toEqual({ top: 80, bottom: 80, left: 60, right: 368 })
	})

	it("menyisakan ruang atas dan lembar bawah di HP", () => {
		expect(selectPadding(375, 812)).toEqual({ top: 170, bottom: 365, left: 30, right: 30 })
	})
})

describe("homePadding", () => {
	it("memberi ruang kartu di layar lebar", () => {
		expect(homePadding(1440, 900)).toEqual({ top: 20, bottom: 20, left: 20, right: 440 })
	})

	it("memberi ruang lembar bawah di HP", () => {
		expect(homePadding(375, 812)).toEqual({ top: 150, bottom: 357, left: 6, right: 6 })
	})

	it("tetap menghasilkan angka terbatas pada layar 0 piksel", () => {
		const padding = homePadding(0, 0)
		expect(padding).toEqual({ top: 150, bottom: 0, left: 6, right: 6 })
	})
})

describe("comparePadding", () => {
	it("menyisakan ruang selebar kartu perbandingan di layar 1440", () => {
		expect(comparePadding(1440, 900)).toEqual({ top: 80, bottom: 80, left: 60, right: 680 })
	})

	it("memakai separuh lebar layar pada layar sempit", () => {
		expect(comparePadding(1000, 700)).toEqual({ top: 80, bottom: 80, left: 60, right: 500 })
	})

	it("menyisakan ruang bilah di atas dan lembar bawah di HP", () => {
		expect(comparePadding(375, 812)).toEqual({ top: 210, bottom: 365, left: 30, right: 30 })
	})

	it("tetap menghasilkan angka terbatas pada layar 0 piksel", () => {
		expect(comparePadding(0, 0)).toEqual({ top: 210, bottom: 0, left: 30, right: 30 })
	})
})

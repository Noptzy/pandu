import { describe, expect, it } from "vitest"
import {
	formatCount,
	formatDecimal,
	formatLongDate,
	formatRate,
	formatRupiah,
	formatShortDate,
	jakartaDay,
	marginPercent,
} from "../format.ts"

describe("format angka", () => {
	it("memakai gaya Indonesia", () => {
		expect(formatCount(1234567)).toBe("1.234.567")
		expect(formatRate(2.55)).toBe("2,6")
		expect(formatRupiah(22000)).toBe("Rp22.000")
		expect(formatDecimal(0.5)).toBe("0,50")
	})

	it("menghitung margin dan aman saat harga nol", () => {
		expect(marginPercent(22000, 8500)).toBe(61)
		expect(marginPercent(0, 100)).toBe(0)
	})
})

describe("format tanggal", () => {
	it("menulis tanggal pendek dan panjang", () => {
		expect(formatShortDate("2026-12-16")).toBe("16 Des 2026")
		expect(formatLongDate("2026-12-18")).toBe("Jumat, 18 Desember")
	})

	it("mengembalikan teks asli bila tanggal rusak", () => {
		expect(formatShortDate("kemarin")).toBe("kemarin")
		expect(formatLongDate("")).toBe("")
	})

	it("mengikuti tanggal Jakarta", () => {
		const late = new Date("2026-12-23T18:00:00Z")
		expect(jakartaDay(late)).toBe("2026-12-24")
		expect(jakartaDay(late, 1)).toBe("2026-12-23")
	})
})

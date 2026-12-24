import { COMPARE_LETTERS } from "@web/components/features/map"
import { describe, expect, it } from "vitest"
import { COMPARE_COPY } from "../compare-copy.ts"
import { MAX_COMPARE, MIN_COMPARE } from "../compare-limits.ts"

describe("batas perbandingan", () => {
	it("menyediakan satu huruf untuk tiap kecamatan yang boleh dibandingkan", () => {
		expect(COMPARE_LETTERS).toEqual(["A", "B", "C"])
		expect(MAX_COMPARE).toBe(COMPARE_LETTERS.length)
	})

	it("butuh dua kecamatan dan menerima paling banyak tiga", () => {
		expect(MIN_COMPARE).toBe(2)
		expect(MAX_COMPARE).toBe(3)
		expect(MIN_COMPARE).toBeLessThan(MAX_COMPARE)
	})
})

describe("COMPARE_COPY", () => {
	it("menyebut batas tiga kecamatan dengan petunjuk langkah berikutnya", () => {
		expect(COMPARE_COPY.fullTitle).toBe("Maksimal 3 kecamatan")
		expect(COMPARE_COPY.fullHint).toContain("Keluarkan")
	})

	it("tidak memuat teks kosong", () => {
		for (const text of Object.values(COMPARE_COPY)) expect(text.length).toBeGreaterThan(0)
	})

	it("menjelaskan perbandingan tanpa kolom dengan langkah berikutnya", () => {
		expect(COMPARE_COPY.noColumns).toContain("Kosongkan pilihan")
	})
})

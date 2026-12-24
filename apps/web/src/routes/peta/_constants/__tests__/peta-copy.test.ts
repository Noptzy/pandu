import { describe, expect, it } from "vitest"
import { PETA_COPY, SEARCH_ECHO_LIMIT } from "../peta-copy.ts"

describe("PETA_COPY", () => {
	it("tidak memiliki teks kosong", () => {
		for (const text of Object.values(PETA_COPY)) expect(text.trim()).not.toBe("")
	})

	it("memuat ajakan memilih kecamatan persis seperti yang dijanjikan", () => {
		expect(PETA_COPY.promptTitle).toBe("Pilih kecamatan untuk melihat rinciannya")
	})

	it("membatasi gema pencarian pada panjang yang masuk akal", () => {
		expect(SEARCH_ECHO_LIMIT).toBeGreaterThan(0)
		expect(SEARCH_ECHO_LIMIT).toBeLessThanOrEqual(80)
	})
})

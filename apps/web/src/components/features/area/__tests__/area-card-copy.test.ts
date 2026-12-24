import { describe, expect, it } from "vitest"
import {
	AREA_CARD_COPY,
	CARD_STATE,
	COMPETITOR_NOUN,
	DENSITY_CARD_COPY,
} from "../area-card-copy.ts"

describe("AREA_CARD_COPY", () => {
	it("punya tiga keadaan kartu yang berbeda", () => {
		expect(new Set(Object.values(CARD_STATE)).size).toBe(3)
	})

	it("menulis semua teks dengan bahasa sehari-hari tanpa jargon server", () => {
		for (const text of Object.values({ ...AREA_CARD_COPY, ...DENSITY_CARD_COPY })) {
			expect(text.length).toBeGreaterThan(0)
			expect(text).not.toMatch(/error|exception|null|undefined|500/i)
		}
	})

	it("menyebut sumber data dengan atribusi", () => {
		expect(AREA_CARD_COPY.source).toContain("OpenStreetMap")
		expect(AREA_CARD_COPY.source).toContain("Overture Maps")
		expect(AREA_CARD_COPY.source).toContain("BPS")
		expect(DENSITY_CARD_COPY.source).toContain("OpenStreetMap")
	})

	it("memberi kata pesaing untuk kedua profil", () => {
		expect(COMPETITOR_NOUN).toEqual({ kopi: "kafe", makan: "restoran" })
	})
})

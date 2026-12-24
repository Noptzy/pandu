import { describe, expect, it } from "vitest"
import { asChoice, CHOICE_LABELS, CRITERIA, PRESET_IDS, PRESET_WEIGHTS } from "../criteria.ts"

describe("kriteria", () => {
	it("punya enam kriteria dengan dua biaya", () => {
		expect(CRITERIA).toHaveLength(6)
		expect(CRITERIA.filter((entry) => entry.isCost).map((entry) => entry.key)).toEqual([
			"biaya",
			"basi",
		])
	})

	it.each(PRESET_IDS)("preset %s berjumlah 100 dan berlabel", (preset) => {
		const total = Object.values(PRESET_WEIGHTS[preset]).reduce((sum, value) => sum + value, 0)
		expect(total).toBe(100)
		expect(CHOICE_LABELS[preset]).toMatch(/^Fokus /)
	})

	it("menganggap pilihan tidak dikenal sebagai kustom", () => {
		expect(asChoice("modal")).toBe("modal")
		expect(asChoice("__proto__")).toBe("custom")
		expect(asChoice("")).toBe("custom")
	})
})

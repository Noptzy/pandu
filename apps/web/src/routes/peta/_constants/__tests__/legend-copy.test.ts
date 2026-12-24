import { describe, expect, it } from "vitest"
import { LEGEND_COPY, LEGEND_RAMPS } from "../legend-copy.ts"
import { PETA_MODES } from "../modes.ts"

describe("LEGEND_COPY", () => {
	it("punya keterangan untuk setiap mode peta", () => {
		for (const mode of PETA_MODES) {
			expect(LEGEND_COPY[mode].title.length).toBeGreaterThan(0)
			expect(LEGEND_COPY[mode].low).not.toBe(LEGEND_COPY[mode].high)
		}
	})

	it("memakai label kepadatan pada mode kepadatan dan peringkat pada mode skor", () => {
		expect(LEGEND_COPY.sebaran.high).toBe("Paling padat")
		expect(LEGEND_COPY.kopi.high).toBe("Peringkat atas")
		expect(LEGEND_COPY.makan.title).toBe("Skor warung makan")
	})

	it("memakai lima tingkat warna berurutan", () => {
		expect(LEGEND_RAMPS).toEqual([0, 1, 2, 3, 4])
	})
})

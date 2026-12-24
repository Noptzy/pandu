import {
	EMPTY_ANSWERS,
	type WelcomeAnswers,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import { buildAreas } from "@web/test-utils/sambutan-fixtures"
import { describe, expect, it } from "vitest"
import { buildSummary, customerLabels, selectedArea } from "../summary-rows.ts"

const COFFEE = buildAreas("coffee")
const EATERY = buildAreas("eatery")

function answers(patch: Partial<WelcomeAnswers>): WelcomeAnswers {
	return { ...EMPTY_ANSWERS, stage: "baru", fnbType: "kopi", ...patch }
}

describe("buildSummary", () => {
	it("lists the answers of a new coffee business with the top three areas", () => {
		const view = buildSummary(answers({}), COFFEE)
		expect(view.rows).toEqual([
			{ label: "Tahap usaha", value: "Baru mau buka" },
			{ label: "Jenis usaha", value: "Kedai kopi" },
			{ label: "Pelanggan utama", value: "Belum dipilih" },
			{ label: "Kisaran harga", value: "Menengah" },
			{ label: "Profil skor", value: "Kedai kopi, 6 faktor" },
		])
		expect(view.note).toBe(
			"Tiga area teratas untuk kedai kopi: Kiaracondong (70), Bojongloa Kaler (68), Bandung Kulon (67).",
		)
	})

	it("adds the current district and its score from the API for a running business", () => {
		const view = buildSummary(answers({ stage: "jalan", areaId: 15 }), COFFEE)
		expect(view.rows[1]).toEqual({ label: "Lokasi sekarang", value: "Kiaracondong" })
		expect(view.note).toBe(
			"Kiaracondong mendapat skor 70 untuk kedai kopi (potensial, peringkat 1 dari 30).",
		)
	})

	it("writes the eatery profile and its rank for a branch of a warung makan", () => {
		const view = buildSummary(
			answers({ stage: "cabang", areaId: 7, fnbType: "makan", priceRange: "premium" }),
			EATERY,
		)
		expect(view.rows.at(-1)).toEqual({ label: "Profil skor", value: "Warung makan, 6 faktor" })
		expect(view.note).toContain(
			"Cidadap mendapat skor 25 untuk warung makan (kurang potensial, peringkat 1 dari 30)",
		)
	})

	it("lists every customer in the order of the options", () => {
		const view = buildSummary(
			answers({ customers: ["wisatawan", "mahasiswa", "pekerja_kantor", "keluarga"] }),
			COFFEE,
		)
		expect(view.rows.find((row) => row.label === "Pelanggan utama")?.value).toBe(
			"Mahasiswa, Pekerja kantor, Keluarga, Wisatawan",
		)
	})

	it("ignores a district left over from a new business", () => {
		const view = buildSummary(answers({ stage: "baru", areaId: 15 }), COFFEE)
		expect(view.rows.some((row) => row.label === "Lokasi sekarang")).toBe(false)
	})

	it("leaves the note empty while the list is missing or empty", () => {
		expect(buildSummary(answers({}), undefined).note).toBe("")
		expect(buildSummary(answers({}), []).note).toBe("")
		expect(buildSummary(answers({ stage: "jalan", areaId: 15 }), undefined).note).toBe("")
	})

	it("does not crash when the district is not in the list", () => {
		expect(() => buildSummary(answers({ stage: "jalan", areaId: 99 }), COFFEE)).not.toThrow()
	})
})

describe("selectedArea", () => {
	it("finds the chosen district only when the stage asks for one", () => {
		expect(selectedArea(answers({ stage: "jalan", areaId: 1 }), COFFEE)?.name).toBe("Coblong")
		expect(selectedArea(answers({ stage: "baru", areaId: 1 }), COFFEE)).toBeNull()
		expect(selectedArea(answers({ stage: "jalan", areaId: null }), COFFEE)).toBeNull()
	})
})

describe("customerLabels", () => {
	it("is empty without customers", () => {
		expect(customerLabels(answers({}))).toEqual([])
	})
})

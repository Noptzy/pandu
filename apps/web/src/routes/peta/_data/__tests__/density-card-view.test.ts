import { AREA_SUMMARIES, KIARACONDONG_DETAIL } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toDensityCardView, toDensityScoreChoices } from "../density-card-view.ts"

describe("toDensityCardView", () => {
	it("menyusun jumlah usaha, luas, dan dua kalimat pesaing untuk kedai kopi", () => {
		const view = toDensityCardView(KIARACONDONG_DETAIL, "kopi")
		expect(view.sentence).toMatch(
			/^\d+ kafe, \d+ restoran, dan \d+ kedai camilan di wilayah seluas 5,7 km²\.$/,
		)
		expect(view.competitorLines).toEqual([
			{
				id: "competitor-certain",
				text: "28 kafe pasti terpetakan, ditambah 9 yang belum pasti dan dihitung setengah",
			},
			{
				id: "competitor-customers",
				text: "Sekitar 108 ribu calon pelanggan tinggal di kecamatan ini",
			},
		])
	})

	it("memakai kata restoran untuk warung makan", () => {
		expect(toDensityCardView(KIARACONDONG_DETAIL, "makan").competitorLines[0]?.text).toContain(
			"28 restoran pasti",
		)
	})

	it("menghilangkan kalimat tambahan bila tidak ada titik yang belum pasti", () => {
		const view = toDensityCardView(
			{ ...KIARACONDONG_DETAIL, competitors: 28, competitorsCertain: 28 },
			"kopi",
		)
		expect(view.competitorLines[0]?.text).toBe("28 kafe pasti terpetakan")
	})

	it("tidak menampilkan angka negatif bila data tidak masuk akal", () => {
		const view = toDensityCardView(
			{ ...KIARACONDONG_DETAIL, competitors: 3, competitorsCertain: 10 },
			"kopi",
		)
		expect(view.competitorLines[0]?.text).toBe("10 kafe pasti terpetakan")
	})

	it("menulis jumlah calon pelanggan kecil tanpa kata ribu", () => {
		const view = toDensityCardView({ ...KIARACONDONG_DETAIL, potentialCustomers: 300 }, "kopi")
		expect(view.competitorLines[1]?.text).toBe(
			"Sekitar 300 calon pelanggan tinggal di kecamatan ini",
		)
	})
})

describe("toDensityScoreChoices", () => {
	it("mengambil skor kedai kopi dan warung makan dari kedua daftar", () => {
		const eatery = AREA_SUMMARIES.map((summary) => ({ ...summary, score: 11 }))
		expect(toDensityScoreChoices(15, AREA_SUMMARIES, eatery)).toEqual([
			{ mode: "kopi", label: "Kedai kopi", value: "70", ariaLabel: "Kedai kopi, skor 70" },
			{ mode: "makan", label: "Warung makan", value: "11", ariaLabel: "Warung makan, skor 11" },
		])
	})

	it("memakai strip bila kecamatan tidak ada di salah satu daftar", () => {
		expect(toDensityScoreChoices(999, AREA_SUMMARIES, []).map((choice) => choice.value)).toEqual([
			"-",
			"-",
		])
	})
})

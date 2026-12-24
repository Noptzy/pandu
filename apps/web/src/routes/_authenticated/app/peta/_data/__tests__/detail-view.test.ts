import { COBLONG, COBLONG_DETAIL } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { profileTitle, toDetailHeader, toDetailSentence } from "../detail-view.ts"

describe("rincian kecamatan", () => {
	it("menulis judul dengan peringkat dan jenis usaha", () => {
		expect(toDetailHeader(COBLONG, 30, "kopi")).toMatchObject({
			title: "Coblong",
			subtitle: "Kedai kopi, peringkat 12 dari 30",
			score: "54",
			unit: "dari 100",
		})
		expect(profileTitle("makan")).toBe("Warung makan")
	})

	it("merangkum pesaing, calon pelanggan, dan keyakinan data", () => {
		expect(toDetailSentence(COBLONG_DETAIL)).toBe(
			"223 kafe dan 475 restoran, sekitar 97 ribu calon pelanggan. Keyakinan data tinggi.",
		)
	})

	it("tidak menulis keyakinan kosong dan tahan angka rusak", () => {
		const sentence = toDetailSentence({
			...COBLONG_DETAIL,
			confidence: " ",
			potentialCustomers: Number.NaN,
		})
		expect(sentence).toBe("223 kafe dan 475 restoran, sekitar - calon pelanggan.")
	})
})

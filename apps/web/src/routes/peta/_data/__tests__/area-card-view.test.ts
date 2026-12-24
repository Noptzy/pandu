import { KIARACONDONG_DETAIL } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toAreaCardView } from "../area-card-view.ts"

describe("toAreaCardView", () => {
	it("menyatukan kalimat ringkas, faktor, alasan, dan risiko", () => {
		const view = toAreaCardView(KIARACONDONG_DETAIL)
		expect(view.sentence).toMatch(
			/^Ada \d+ kafe dan \d+ restoran untuk sekitar 108 ribu calon pelanggan\. Keyakinan data tinggi\.$/,
		)
		expect(view.factors?.title).toBe("Enam faktor, dibanding kecamatan lain")
		expect(view.factors?.items.map((factor) => factor.label)).toEqual(["Permintaan", "Persaingan"])
		expect(view.reasons?.items).toEqual([
			{ id: "reason-0", text: "Calon pelanggan sekitar 108.451 orang." },
		])
		expect(view.risks?.items).toEqual([
			{ id: "risk-0", text: "Persaingan lemah: 28 pesaing terpetakan." },
		])
	})

	it("tidak membuat seksi untuk alasan, risiko, dan faktor yang kosong", () => {
		const view = toAreaCardView({
			...KIARACONDONG_DETAIL,
			confidence: "",
			factors: [],
			reasons: [],
			risks: ["  "],
		})
		expect(view.sentence).toMatch(/calon pelanggan\.$/)
		expect(view.factors).toBeNull()
		expect(view.reasons).toBeNull()
		expect(view.risks).toBeNull()
	})

	it("menjaga teks alasan yang sangat panjang utuh", () => {
		const long = "x".repeat(4000)
		expect(
			toAreaCardView({ ...KIARACONDONG_DETAIL, reasons: [long] }).reasons?.items[0]?.text,
		).toBe(long)
	})
})

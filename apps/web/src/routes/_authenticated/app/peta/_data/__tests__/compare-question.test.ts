import { describe, expect, it } from "vitest"
import { compareQuestion } from "../compare-question.ts"

describe("compareQuestion", () => {
	it("menyebut semua kecamatan dan jenis usaha", () => {
		expect(compareQuestion(["Coblong", "Sukajadi", "Lengkong"], "makan")).toBe(
			"Bandingkan Coblong, Sukajadi, dan Lengkong untuk warung makan. Mana yang paling cocok dan kenapa?",
		)
	})

	it("menyambung dua nama dengan kata dan", () => {
		expect(compareQuestion(["Coblong", "Andir"], "kopi")).toContain(
			"Coblong dan Andir untuk kedai kopi",
		)
	})
})

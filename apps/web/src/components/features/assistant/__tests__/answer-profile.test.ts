import { describe, expect, it } from "vitest"
import { MODE_PROFILE, modeOf } from "../answer-profile.ts"

describe("modeOf", () => {
	it("memakai kedai kopi bila jawaban tidak menyebut jenis usaha", () => {
		expect(modeOf(null)).toBe("kopi")
		expect(modeOf({ mode: null, select: 1, compare: [] })).toBe("kopi")
		expect(modeOf({ mode: "makan", select: null, compare: [] })).toBe("makan")
	})

	it("memetakan tiap mode ke profil skor", () => {
		expect(MODE_PROFILE).toEqual({ kopi: "coffee", makan: "eatery", sebaran: "coffee" })
	})
})

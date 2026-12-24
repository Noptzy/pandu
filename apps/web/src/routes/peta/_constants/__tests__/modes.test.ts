import { describe, expect, it } from "vitest"
import {
	DEFAULT_MODE,
	findMode,
	LEFT_PANEL_TITLE,
	MODE_COPY,
	MODE_ITEMS,
	MODE_PROFILE,
	PETA_MODES,
	PROFILE_AREA,
} from "../modes.ts"

describe("modes", () => {
	it("mengurutkan mode seperti prototipe dan memulai dari kedai kopi", () => {
		expect(PETA_MODES).toEqual(["kopi", "makan", "sebaran"])
		expect(DEFAULT_MODE).toBe("kopi")
	})

	it("memetakan mode ke profil data, dengan kepadatan memakai profil mana pun", () => {
		expect(MODE_PROFILE).toEqual({ kopi: "coffee", makan: "eatery", sebaran: "coffee" })
		expect(PROFILE_AREA).toEqual({ kopi: "coffee", makan: "eatery" })
	})

	it("memberi label bahasa biasa pada tiap mode", () => {
		expect(MODE_ITEMS).toEqual([
			{ id: "kopi", label: "Skor kedai kopi" },
			{ id: "makan", label: "Skor warung makan" },
			{ id: "sebaran", label: "Kepadatan F&B" },
		])
		expect(MODE_COPY.sebaran.valueCaption).toBe("titik usaha per km²")
		expect(MODE_COPY.kopi.valueCaption).toBeNull()
	})

	it("mengenali mode yang sah dan menolak sisanya", () => {
		expect(findMode("makan")).toBe("makan")
		for (const bad of ["", " kopi", "KOPI", "__proto__", "constructor", "😀", "kopi,makan"]) {
			expect(findMode(bad)).toBeUndefined()
		}
	})

	it("menamai panel kiri", () => {
		expect(LEFT_PANEL_TITLE).toBe("Daftar kecamatan")
	})
})

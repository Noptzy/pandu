import { describe, expect, it } from "vitest"
import { homePadding, selectPadding } from "../dashboard-padding.ts"

describe("ruang kamera peta dashboard", () => {
	it("menyisakan tempat untuk panel kiri dan kanan di layar lebar", () => {
		expect(selectPadding(1280)).toEqual({ top: 60, bottom: 60, left: 340, right: 430 })
		expect(homePadding(1280)).toEqual({ top: 30, bottom: 30, left: 330, right: 420 })
	})

	it("menyisakan tempat untuk panel bawah di HP, termasuk tepat di batas", () => {
		expect(selectPadding(860)).toEqual({ top: 60, bottom: 380, left: 40, right: 40 })
		expect(homePadding(375)).toEqual({ top: 80, bottom: 380, left: 10, right: 10 })
	})
})

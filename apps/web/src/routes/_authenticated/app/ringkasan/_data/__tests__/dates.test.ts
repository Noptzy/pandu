import { describe, expect, it } from "vitest"
import { isSameDay, shortToday, todayLabel } from "../dates.ts"

const LATE_UTC = new Date("2026-12-23T18:30:00Z")

describe("tanggal Beranda", () => {
	it("memakai tanggal Jakarta, bukan UTC", () => {
		expect(todayLabel(LATE_UTC)).toBe("Kamis, 24 Desember 2026")
		expect(shortToday(LATE_UTC)).toBe("24 Des")
	})

	it("membandingkan hari menurut Jakarta", () => {
		expect(isSameDay("2026-12-23T17:00:00Z", LATE_UTC)).toBe(true)
		expect(isSameDay("2026-12-23T16:59:00Z", LATE_UTC)).toBe(false)
	})

	it.each(["", "bukan-tanggal"])("menganggap cap waktu %j bukan hari ini", (value) => {
		expect(isSameDay(value, LATE_UTC)).toBe(false)
	})
})

import { describe, expect, it } from "vitest"
import { conversationMoment, decidedMoment } from "../moment-text.ts"

const NOW = new Date("2026-12-24T17:30:00Z")

describe("conversationMoment", () => {
	it.each([
		["2026-12-24T17:29:30Z", "Baru saja"],
		["2026-12-24T17:05:00Z", "Hari ini, 00.05"],
		["2026-12-24T16:59:00Z", "Kemarin, 23.59"],
		["2026-12-20T03:00:00Z", "20 Desember"],
		["2025-12-24T03:00:00Z", "24 Desember 2025"],
		["bukan tanggal", ""],
	])("%s menjadi %s menurut waktu Jakarta", (iso, text) => {
		expect(conversationMoment(iso, NOW)).toBe(text)
	})
})

describe("decidedMoment", () => {
	it.each([
		["2026-12-24T17:30:10Z", "baru saja"],
		["2026-12-24T17:05:00Z", "00.05"],
		["2026-12-24T16:59:00Z", "kemarin 23.59"],
		["2026-12-20T03:00:00Z", "20 Des"],
		[null, ""],
		[undefined, ""],
	])("%s menjadi %s", (iso, text) => {
		expect(decidedMoment(iso, NOW)).toBe(text)
	})
})

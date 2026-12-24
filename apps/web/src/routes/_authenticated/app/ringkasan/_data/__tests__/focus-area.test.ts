import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { buildAreas } from "@web/test-utils/sambutan-fixtures"
import { describe, expect, it } from "vitest"
import { byRank, focusArea, profileFor } from "../focus-area.ts"

const AREAS = buildAreas("coffee")

describe("profileFor", () => {
	it.each([
		["kopi", "coffee"],
		["makan", "eatery"],
		["online", "eatery"],
		["tidak-dikenal", "coffee"],
		[null, "coffee"],
		[undefined, "coffee"],
	])("memetakan jenis usaha %s ke profil %s", (type, profile) => {
		expect(profileFor(type)).toBe(profile)
	})
})

describe("focusArea", () => {
	it("memakai kecamatan usaha sendiri, termasuk yang bernomor nol", () => {
		const focus = focusArea(AREAS, { ...SAVED_BUSINESS, areaId: 0 })
		expect(focus).toMatchObject({ isOwn: true, area: { id: 0, name: "Sukasari" } })
	})

	it.each([
		["belum memilih kecamatan", { areaId: null }],
		["baru mau buka", { stage: "baru" }],
		["kecamatan tidak ada di daftar", { areaId: 999 }],
	])("memakai peringkat teratas saat %s", (_case, change) => {
		const focus = focusArea(AREAS, { ...SAVED_BUSINESS, ...change })
		expect(focus).toMatchObject({ isOwn: false, area: { rank: 1 } })
	})

	it("tidak punya fokus saat daftar kecamatan kosong", () => {
		expect(focusArea([], SAVED_BUSINESS)).toBeNull()
	})

	it("mengurutkan peringkat tanpa mengubah daftar asal", () => {
		const reversed = [...AREAS].reverse()
		expect(byRank(reversed)[0]?.rank).toBe(1)
		expect(reversed[0]?.rank).toBe(30)
	})
})

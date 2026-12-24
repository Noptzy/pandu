import { describe, expect, it } from "vitest"
import { LANDING_NAV_LINKS, SECTION_IDS } from "../section-ids.ts"

describe("SECTION_IDS", () => {
	const ids = Object.values(SECTION_IDS)

	it("tidak pernah memakai id yang sama dua kali", () => {
		expect(new Set(ids).size).toBe(ids.length)
	})

	it("hanya memakai huruf kecil", () => {
		for (const id of ids) expect(id).toMatch(/^[a-z]+$/)
	})

	it("mencakup semua tautan navigasi", () => {
		expect(LANDING_NAV_LINKS.map((link) => link.hash)).toEqual(ids)
	})
})

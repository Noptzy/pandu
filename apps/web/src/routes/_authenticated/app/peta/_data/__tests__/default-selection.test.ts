import { BUSINESS } from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { buildSummaries } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import { defaultAreaId, homeProfile } from "../default-selection.ts"

const summaries = buildSummaries()

describe("homeProfile", () => {
	it("mengikuti jenis usaha dan jatuh ke kedai kopi", () => {
		expect(homeProfile({ ...BUSINESS, fnbType: "makan" })).toBe("makan")
		expect(homeProfile({ ...BUSINESS, fnbType: null })).toBe("kopi")
		expect(homeProfile({ ...BUSINESS, fnbType: "lainnya" })).toBe("kopi")
		expect(homeProfile(undefined)).toBe("kopi")
	})
})

describe("defaultAreaId", () => {
	it("membuka kecamatan usaha yang sudah berjalan", () => {
		expect(defaultAreaId(BUSINESS, summaries)).toBe(3)
	})

	it("membuka peringkat teratas untuk usaha yang belum buka", () => {
		expect(defaultAreaId({ ...BUSINESS, stage: "baru" }, summaries)).toBe(0)
	})

	it("membuka peringkat teratas saat kecamatan usaha kosong atau tidak dikenal", () => {
		expect(defaultAreaId({ ...BUSINESS, areaId: null }, summaries)).toBe(0)
		expect(defaultAreaId({ ...BUSINESS, areaId: 99 }, summaries)).toBe(0)
		expect(defaultAreaId(undefined, summaries)).toBe(0)
	})

	it("tidak memilih apa pun tanpa data kecamatan", () => {
		expect(defaultAreaId(BUSINESS, [])).toBeNull()
	})
})

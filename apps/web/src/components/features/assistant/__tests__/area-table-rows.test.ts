import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it } from "vitest"
import { byRank, toAreaTableRows } from "../area-table-rows.ts"

const base = buildComparison([1, 2, 3])
const comparison = {
	...base,
	areas: base.areas.map((area, index) => ({ ...area, rank: 3 - index })),
}

describe("toAreaTableRows", () => {
	it("mengurutkan menurut peringkat dan memberi huruf seperti di peta", () => {
		const rows = toAreaTableRows(comparison, "kopi")
		expect(rows.map((row) => row.id)).toEqual(byRank(comparison.areas).map((area) => area.id))
		expect(rows.map((row) => row.letter)).toEqual(["A", "B", "C"])
		expect(rows.map((row) => row.isLead)).toEqual([true, false, false])
	})

	it("menghitung pesaing sesuai jenis usaha", () => {
		expect(toAreaTableRows(comparison, "kopi")[0]?.rivals).toMatch(/ kafe$/)
		expect(toAreaTableRows(comparison, "makan")[0]?.rivals).toMatch(/ restoran$/)
	})
})

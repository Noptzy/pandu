import { makePriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toPlanDialog } from "../plan-dialog-view.ts"

describe("toPlanDialog", () => {
	it("merinci menu yang dibuat dan mengingatkan masa simpan", () => {
		const view = toPlanDialog(makePriority())
		expect(view.summary).toBe("2 menu dibuat, 1 menu tidak perlu dibuat")
		expect(view.rows.map((row) => row.value)).toEqual(["40 gelas", "31 porsi"])
		expect(view.risks).toHaveLength(1)
		expect(view.risks[0]).toMatch(/^Dimsum Ayam tidak dibuat\. .*masa simpan.*\.$/)
	})

	it("aman untuk daftar kosong", () => {
		expect(toPlanDialog({ ...makePriority(), items: [] })).toEqual({
			summary: "0 menu dibuat, 0 menu tidak perlu dibuat",
			rows: [],
			risks: [],
		})
	})
})

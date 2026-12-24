import type { Approval } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { makePriority, PLAN_APPROVAL } from "../../__tests__/priority-fixtures.ts"
import { isPlanUsed, isSamePlan } from "../plan-check.ts"

const priority = makePriority()

const SAME: Approval = {
	...PLAN_APPROVAL,
	details: [
		{ label: "Menu dibuat", value: "2 menu" },
		{ label: "Es Kopi Susu", value: "40 gelas" },
		{ label: "Rice Bowl Ayam", value: "31 porsi" },
	],
}

describe("isSamePlan", () => {
	it("menerima rencana dengan hari, menu, dan jumlah yang sama", () => {
		expect(isSamePlan(SAME, priority)).toBe(true)
	})

	it.each([
		[
			"jumlahnya beda",
			{ details: [...SAME.details.slice(0, 2), { label: "Rice Bowl Ayam", value: "9 porsi" }] },
		],
		[
			"jumlah menunya beda",
			{ details: [{ label: "Menu dibuat", value: "3 menu" }, ...SAME.details.slice(1)] },
		],
		["harinya beda", { title: "Simpan rencana produksi Sabtu, 26 Desember" }],
		["jenis izinnya beda", { kind: "save_watchlist" as const }],
	])("menolak bila %s", (_name, changes) => {
		expect(isSamePlan({ ...SAME, ...changes }, priority)).toBe(false)
	})
})

describe("isPlanUsed", () => {
	it("hanya benar untuk rencana yang disetujui", () => {
		expect(isPlanUsed([{ ...SAME, status: "approved" }], priority)).toBe(true)
		expect(isPlanUsed([{ ...SAME, status: "rejected" }], priority)).toBe(false)
		expect(isPlanUsed([], priority)).toBe(false)
	})
})

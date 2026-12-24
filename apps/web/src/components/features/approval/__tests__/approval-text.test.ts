import type { Approval } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { approvalOutcome, approvalQuestion, decisionNotice } from "../approval-text.ts"

const BASE: Approval = {
	id: "a",
	kind: "save_production_plan",
	status: "approved",
	title: "Pakai rencana produksi Jumat, 25 Desember",
	description: "",
	details: [],
	requestedAt: "2026-12-24T00:00:00Z",
}

describe("approvalQuestion", () => {
	it("selalu berupa pertanyaan dengan satu tanda tanya", () => {
		expect(approvalQuestion("Simpan Coblong")).toBe("Simpan Coblong?")
		expect(approvalQuestion(" Simpan Coblong? ")).toBe("Simpan Coblong?")
	})
})

describe("approvalOutcome", () => {
	it("belum ada hasil selama menunggu", () => {
		expect(approvalOutcome({ ...BASE, status: "pending" })).toBeNull()
	})

	it("menyebut tanggal rencana dan jumlah baris dari judulnya", () => {
		expect(approvalOutcome(BASE)).toEqual({ lead: "Rencana 25 Desember", rest: " dipakai" })
		const rows = { ...BASE, kind: "delete_duplicate_sales", title: "Hapus 3 baris ganda" } as const
		expect(approvalOutcome(rows)?.lead).toBe("3 baris ganda")
	})

	it("tetap terbaca saat judulnya tidak menyebut tanggal", () => {
		expect(approvalOutcome({ ...BASE, title: "Pakai rencana" })?.lead).toBe("Rencana produksi")
	})

	it("menyebut penolakan tanpa menyalahkan", () => {
		expect(approvalOutcome({ ...BASE, status: "rejected" })?.rest).toBe("Rencana tidak dipakai")
	})
})

describe("decisionNotice", () => {
	it("menyebut nama kecamatan saat menyimpan incaran", () => {
		const details = [{ label: "Area", value: "Coblong" }]
		const saved = { ...BASE, kind: "save_watchlist", details } as const
		expect(decisionNotice(saved, "approve").title).toBe("Coblong disimpan ke daftar incaran")
	})
})

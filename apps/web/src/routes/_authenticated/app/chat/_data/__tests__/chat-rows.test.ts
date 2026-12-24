import {
	conversation,
	decided,
	NOW,
} from "@web/routes/_authenticated/app/chat/__tests__/chat-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toConversationRows, toDecidedRows } from "../chat-rows.ts"

describe("toConversationRows", () => {
	it("menandai percakapan yang terbuka dan yang menunggu izin", () => {
		const rows = toConversationRows(
			[conversation({ waiting: true }), conversation({ id: "c2" })],
			"c2",
			NOW,
		)
		expect(rows[0]).toMatchObject({ detail: "Menunggu izinmu", isWaiting: true, isCurrent: false })
		expect(rows[1]).toMatchObject({ detail: "Hari ini, 09.14", isWaiting: false, isCurrent: true })
	})

	it("aman untuk riwayat kosong", () => {
		expect(toConversationRows([], null, NOW)).toEqual([])
	})
})

describe("toDecidedRows", () => {
	it("mengurutkan dari yang terbaru dan membuang yang belum diputuskan", () => {
		const rows = toDecidedRows(
			[
				decided({ id: "lama", decidedAt: "2026-12-22T02:00:00Z" }),
				decided({ id: "tunggu", status: "pending", decidedAt: null }),
				decided({ id: "baru", status: "rejected" }),
			],
			NOW,
		)
		expect(rows.map((row) => row.id)).toEqual(["baru", "lama"])
		expect(rows.map((row) => row.detail)).toEqual(["Ditolak, 09.00", "Disetujui, 22 Des"])
	})

	it("memakai waktu permintaan bila waktu putusan hilang, dan membatasi lima baris", () => {
		const many = Array.from({ length: 9 }, (_, index) =>
			decided({ id: `a${index}`, decidedAt: null }),
		)
		const rows = toDecidedRows(many, NOW)
		expect(rows).toHaveLength(5)
		expect(rows[0]?.detail).toBe("Disetujui, 08.00")
	})

	it("tidak menulis tanggal rusak", () => {
		expect(toDecidedRows([decided({ decidedAt: "kemarin" })], NOW)[0]?.detail).toBe("Disetujui")
	})
})

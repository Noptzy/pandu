import { IMPORT_PREVIEW } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it } from "vitest"
import { MAX_SHOWN_ROWS, toPreviewView } from "../import-view.ts"

describe("toPreviewView", () => {
	it("menaruh baris bermasalah di atas", () => {
		const view = toPreviewView(IMPORT_PREVIEW)
		expect(view.rows.map((row) => row.line)).toEqual([3, 4, 2])
		expect(view.rows[0]).toMatchObject({ status: "Rusak", reason: "Tanggal belum diisi" })
		expect(view.rows[0]?.title).toContain("Tanpa nama menu")
		expect(view.saveLabel).toBe("Simpan 1 baris")
	})

	it("menutup tombol simpan saat tidak ada baris sah", () => {
		const view = toPreviewView({
			...IMPORT_PREVIEW,
			summary: { total: 2, valid: 0, invalid: 1, duplicate: 1 },
		})
		expect(view.canSave).toBe(false)
	})

	it("membatasi baris yang ditampilkan", () => {
		const rows = Array.from({ length: 250 }, (_, index) => ({
			line: index + 2,
			productName: "A",
			status: "valid",
		}))
		const view = toPreviewView({ ...IMPORT_PREVIEW, rows })
		expect(view.rows).toHaveLength(MAX_SHOWN_ROWS)
		expect(view.hiddenNote).toBe("150 baris lain tidak ditampilkan.")
	})
})

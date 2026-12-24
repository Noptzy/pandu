import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { toPreviewView } from "@web/routes/_authenticated/app/produksi/_data/import-view.ts"
import { IMPORT_PREVIEW } from "@web/test-utils/kitchen-fixtures.ts"
import { describe, expect, it, vi } from "vitest"
import { ImportPreviewDialog } from "../import-preview-dialog.tsx"

describe("ImportPreviewDialog", () => {
	it("menampilkan alasan baris rusak dan bisa disimpan atau dibatalkan", async () => {
		const onSave = vi.fn()
		const onCancel = vi.fn()
		render(
			<ImportPreviewDialog
				view={toPreviewView(IMPORT_PREVIEW)}
				isSaving={false}
				onSave={onSave}
				onCancel={onCancel}
			/>,
		)
		expect(screen.getByText("Tanggal belum diisi")).toBeInTheDocument()
		await userEvent.click(screen.getByRole("button", { name: "Simpan 1 baris" }))
		await userEvent.click(screen.getByRole("button", { name: "Batal" }))
		expect(onSave).toHaveBeenCalledOnce()
		expect(onCancel).toHaveBeenCalledOnce()
	})

	it("tidak bisa menyimpan bila tidak ada baris sah", () => {
		const summary = { total: 1, valid: 0, invalid: 1, duplicate: 0 }
		render(
			<ImportPreviewDialog
				view={toPreviewView({ ...IMPORT_PREVIEW, summary })}
				isSaving={false}
				onSave={vi.fn()}
				onCancel={vi.fn()}
			/>,
		)
		expect(screen.getByRole("button", { name: "Tidak ada yang bisa disimpan" })).toBeDisabled()
	})
})

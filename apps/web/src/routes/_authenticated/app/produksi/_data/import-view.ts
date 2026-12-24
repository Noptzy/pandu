import type { ImportPreview, ImportRow } from "../_apis/sales.ts"
import { formatCount, formatRupiah, formatShortDate } from "./format.ts"

export const MAX_SHOWN_ROWS = 100

export type PreviewRowView = {
	line: number
	title: string
	detail: string
	status: string
	isProblem: boolean
	reason: string | null
}

const STATUS_LABELS: Record<string, string> = {
	valid: "Siap disimpan",
	invalid: "Rusak",
	duplicate: "Ganda",
}

function detailOf(row: ImportRow): string {
	const date = row.date ? formatShortDate(row.date) : "Tanggal tidak terbaca"
	const quantity =
		typeof row.quantity === "number"
			? `${formatCount(row.quantity)} terjual`
			: "jumlah tidak terbaca"
	const revenue =
		typeof row.revenue === "number" ? formatRupiah(row.revenue) : "pendapatan tidak terbaca"
	return `${date} · ${quantity} · ${revenue}`
}

function toRow(row: ImportRow): PreviewRowView {
	return {
		line: row.line,
		title: `Baris ${row.line} · ${row.productName || "Tanpa nama menu"}`,
		detail: detailOf(row),
		status: STATUS_LABELS[row.status] ?? "Rusak",
		isProblem: row.status !== "valid",
		reason: row.reason ?? null,
	}
}

export function toPreviewView(preview: ImportPreview) {
	const { total, valid, invalid, duplicate } = preview.summary
	const problems = preview.rows.filter((row) => row.status !== "valid")
	const clean = preview.rows.filter((row) => row.status === "valid")
	const rows = [...problems, ...clean].slice(0, MAX_SHOWN_ROWS).map(toRow)
	const hidden = preview.rows.length - rows.length
	return {
		description: `${formatCount(total)} baris dibaca. Belum ada yang disimpan.`,
		counts: [
			{ label: "Siap disimpan", value: formatCount(valid) },
			{ label: "Rusak, dilewati", value: formatCount(invalid) },
			{ label: "Ganda, dilewati", value: formatCount(duplicate) },
		],
		rows,
		hiddenNote: hidden > 0 ? `${formatCount(hidden)} baris lain tidak ditampilkan.` : null,
		canSave: valid > 0,
		saveLabel: valid > 0 ? `Simpan ${formatCount(valid)} baris` : "Tidak ada yang bisa disimpan",
	}
}

export type PreviewView = ReturnType<typeof toPreviewView>

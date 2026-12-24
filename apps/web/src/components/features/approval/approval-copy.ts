import type { ToastInput } from "@web/components/ui"
import type { Approval, ApprovalDecision } from "@web/libs/api"

export const APPROVAL_COPY = {
	group: "Menunggu izinmu",
	failed: "Keputusanmu belum tersimpan",
	details: "Rincian yang akan dikerjakan",
} as const

export type ApprovalLabels = { readonly approve: string; readonly reject: string }

export const APPROVAL_LABELS: Record<Approval["kind"], ApprovalLabels> = {
	save_watchlist: { approve: "Simpan", reject: "Jangan simpan" },
	save_production_plan: { approve: "Pakai rencana", reject: "Jangan dulu" },
	delete_duplicate_sales: { approve: "Hapus baris ganda", reject: "Biarkan" },
}

const APPROVED_TOASTS: Record<Approval["kind"], ToastInput> = {
	save_watchlist: { kind: "success", title: "Disimpan ke daftar incaran" },
	save_production_plan: {
		kind: "success",
		title: "Rencana besok dipakai",
		text: "Bisa dilihat lagi di halaman Produksi",
	},
	delete_duplicate_sales: {
		kind: "success",
		title: "Baris ganda dihapus",
		text: "Prioritas produksi dihitung ulang dari data bersih",
	},
}

const REJECTED_TOASTS: Record<Approval["kind"], ToastInput> = {
	save_watchlist: { kind: "info", title: "Tidak disimpan", text: "Tidak ada yang berubah" },
	save_production_plan: {
		kind: "info",
		title: "Rencana tidak dipakai",
		text: "Tidak ada yang berubah",
	},
	delete_duplicate_sales: {
		kind: "info",
		title: "Baris ganda dibiarkan",
		text: "Kamu bisa menghapusnya nanti",
	},
}

const TOASTS: Record<ApprovalDecision, Record<Approval["kind"], ToastInput>> = {
	approve: APPROVED_TOASTS,
	reject: REJECTED_TOASTS,
}

export function decisionToast(kind: Approval["kind"], decision: ApprovalDecision): ToastInput {
	return TOASTS[decision][kind]
}

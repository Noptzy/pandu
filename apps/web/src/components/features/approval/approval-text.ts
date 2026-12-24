import type { ToastInput } from "@web/components/ui"
import type { Approval, ApprovalDecision } from "@web/libs/api"
import { lowerFirst } from "@web/utils/text-case.ts"
import { decisionToast } from "./approval-copy.ts"

export type ApprovalOutcome = { readonly lead: string; readonly rest: string }

type OutcomeOf = (approval: Approval) => ApprovalOutcome

const AREA_LABEL = "Area"
const DAY_IN_TITLE = /(\d{1,2} \p{L}+)\s*$/u
const ROWS_IN_TITLE = /(\d+ baris)/

function areaOf(approval: Approval): string {
	return approval.details.find((detail) => detail.label === AREA_LABEL)?.value ?? ""
}

const REJECTED: Record<Approval["kind"], string> = {
	save_watchlist: "Tidak disimpan",
	save_production_plan: "Rencana tidak dipakai",
	delete_duplicate_sales: "Baris ganda dibiarkan",
}

const APPROVED: Record<Approval["kind"], OutcomeOf> = {
	save_watchlist: (approval) => ({
		lead: areaOf(approval),
		rest: " disimpan ke daftar incaran",
	}),
	save_production_plan: (approval) => ({
		lead: `Rencana ${DAY_IN_TITLE.exec(approval.title)?.[1] ?? "produksi"}`,
		rest: " dipakai",
	}),
	delete_duplicate_sales: (approval) => ({
		lead: `${ROWS_IN_TITLE.exec(approval.title)?.[1] ?? "Baris"} ganda`,
		rest: " dihapus",
	}),
}

export function approvalQuestion(title: string): string {
	return title.trim().endsWith("?") ? title.trim() : `${title.trim()}?`
}

export function approvalOutcome(approval: Approval): ApprovalOutcome | null {
	if (approval.status === "pending") return null
	if (approval.status === "rejected") return { lead: "", rest: REJECTED[approval.kind] }
	return APPROVED[approval.kind](approval)
}

export function decisionNotice(approval: Approval, decision: ApprovalDecision): ToastInput {
	const notice = decisionToast(approval.kind, decision)
	const area = areaOf(approval)
	if (approval.kind !== "save_watchlist" || !area) return notice
	return {
		...notice,
		title: `${area} ${lowerFirst(notice.title)}`,
	}
}

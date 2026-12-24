import { useQuery, useQueryClient } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import {
	type Approval,
	approvalListQueryOptions,
	decideApproval,
	queryKeys,
	toUserMessage,
	useApproveNow,
} from "@web/libs/api"
import { type Priority, priorityQueryOptions, useRequestPlan } from "../_apis/production.ts"
import { formatLongDate } from "../_data/format.ts"
import { isPlanUsed, isSamePlan } from "../_data/plan-check.ts"

class PlanChangedError extends Error {}

const CHANGED = {
	kind: "info",
	title: "Rencananya baru saja berubah",
	text: "Periksa lagi angkanya, lalu tekan Pakai rencana sekali lagi",
} as const

export function useTakePlan(onTaken?: () => void) {
	const client = useQueryClient()
	const priority = useQuery(priorityQueryOptions())
	const pending = useQuery(approvalListQueryOptions("pending"))
	const decided = useQuery(approvalListQueryOptions("decided"))
	const request = useRequestPlan()
	const data = priority.data

	const askFor = async (shown: Priority): Promise<Approval> => {
		const waiting = pending.data?.find((approval) => isSamePlan(approval, shown))
		const approval = waiting ?? (await request.mutateAsync())
		if (isSamePlan(approval, shown)) return approval
		await decideApproval({ id: approval.id, decision: "reject" })
		await client.invalidateQueries({ queryKey: queryKeys.production.all })
		throw new PlanChangedError()
	}

	const approve = useApproveNow(askFor, {
		onDecided: () => {
			const text = data && `Tersimpan untuk ${formatLongDate(data.planDate)}`
			pushToast({ kind: "success", title: "Rencana besok dipakai", text })
			onTaken?.()
		},
		onFailed: (error) => {
			if (error instanceof PlanChangedError) return pushToast(CHANGED)
			pushToast({
				kind: "danger",
				title: "Rencana belum tersimpan",
				text: toUserMessage(error),
			})
		},
	})

	return {
		isReady: Boolean(data?.totalQuantity),
		isUsed: data ? isPlanUsed(decided.data ?? [], data) : false,
		isSending: approve.isPending,
		take: () => {
			if (data && !approve.isPending) approve.mutate(data)
		},
	}
}

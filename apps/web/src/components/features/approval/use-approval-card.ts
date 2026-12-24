import { pushToast } from "@web/components/ui"
import {
	type Approval,
	type ApprovalDecision,
	toUserMessage,
	useDecideApproval,
} from "@web/libs/api"
import { APPROVAL_COPY, APPROVAL_LABELS } from "./approval-copy.ts"
import { approvalOutcome, approvalQuestion, decisionNotice } from "./approval-text.ts"

const KINDS_WITH_DETAILS: readonly Approval["kind"][] = ["delete_duplicate_sales"]

type ApprovalOptions = {
	onDecided?: (approval: Approval) => void
	announces?: boolean
}

export function useApprovalCard(approval: Approval, options: ApprovalOptions = {}) {
	const decide = useDecideApproval({
		onDecided: (result, decision) => {
			if (options.announces) pushToast(decisionNotice(result, decision))
			options.onDecided?.(result)
		},
		onFailed: (error) =>
			pushToast({ kind: "danger", title: APPROVAL_COPY.failed, text: toUserMessage(error) }),
	})
	const current = decide.data ?? approval
	const sending = decide.isPending ? decide.variables.decision : null
	const send = (decision: ApprovalDecision) => () => {
		if (!decide.isPending) decide.mutate({ id: current.id, decision })
	}
	return {
		title: approvalQuestion(current.title),
		description: current.description,
		details: KINDS_WITH_DETAILS.includes(current.kind) ? current.details : [],
		labels: APPROVAL_LABELS[current.kind],
		status: current.status,
		outcome: approvalOutcome(current),
		isBusy: decide.isPending,
		isApproving: sending === "approve",
		isRejecting: sending === "reject",
		approve: send("approve"),
		reject: send("reject"),
	}
}

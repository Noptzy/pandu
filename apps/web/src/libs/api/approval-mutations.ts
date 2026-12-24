import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query"
import type { Approval } from "./approval-queries.ts"
import { api } from "./client.ts"
import { queryKeys } from "./keys.ts"
import { unwrap } from "./unwrap.ts"

export type ApprovalDecision = "approve" | "reject"

export type DecisionInput = { id: string; decision: ApprovalDecision }

type Feedback = {
	onDecided: (approval: Approval, decision: ApprovalDecision) => void
	onFailed: (error: unknown) => void
}

const CHANGED_BY_APPROVAL: Record<Approval["kind"], readonly (readonly string[])[]> = {
	save_watchlist: [queryKeys.watchlist.all],
	save_production_plan: [queryKeys.production.all],
	delete_duplicate_sales: [queryKeys.sales.all, queryKeys.production.all, queryKeys.menu.all],
}

export async function decideApproval({ id, decision }: DecisionInput): Promise<Approval> {
	const options = { params: { path: { id } } }
	const result =
		decision === "approve"
			? await api.POST("/approvals/{id}/approve", undefined, options)
			: await api.POST("/approvals/{id}/reject", undefined, options)
	return unwrap(result)
}

function refreshChanged(client: QueryClient, approval: Approval, decision: ApprovalDecision) {
	if (decision !== "approve") return Promise.resolve([])
	const keys = CHANGED_BY_APPROVAL[approval.kind] ?? []
	return Promise.all(keys.map((queryKey) => client.invalidateQueries({ queryKey })))
}

function refreshApprovals(client: QueryClient) {
	return Promise.all([
		client.invalidateQueries({ queryKey: queryKeys.approvals.all }),
		client.invalidateQueries({ queryKey: queryKeys.conversations.all }),
	])
}

export function useApproveNow<Input>(ask: (input: Input) => Promise<Approval>, feedback: Feedback) {
	const client = useQueryClient()
	return useMutation({
		mutationKey: queryKeys.approvals.approveNow,
		mutationFn: async (input: Input) => {
			const approval = await ask(input)
			return decideApproval({ id: approval.id, decision: "approve" })
		},
		onSuccess: async (approval) => {
			feedback.onDecided(approval, "approve")
			await refreshChanged(client, approval, "approve")
		},
		onError: (error) => feedback.onFailed(error),
		onSettled: () => refreshApprovals(client),
	})
}

export function useDecideApproval(feedback: Feedback) {
	const client = useQueryClient()
	return useMutation({
		mutationKey: queryKeys.approvals.decide,
		mutationFn: decideApproval,
		onSuccess: async (approval, input) => {
			feedback.onDecided(approval, input.decision)
			await refreshChanged(client, approval, input.decision)
		},
		onError: (error) => feedback.onFailed(error),
		onSettled: () => refreshApprovals(client),
	})
}

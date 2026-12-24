import { useQuery } from "@tanstack/react-query"
import { type Approval, approvalListQueryOptions } from "@web/libs/api"

const countItems = (items: Approval[]) => items.length

export function useApprovalCount(): number {
	return useQuery({ ...approvalListQueryOptions("pending"), select: countItems }).data ?? 0
}

import { queryOptions } from "@tanstack/react-query"
import { api } from "./client.ts"
import { queryKeys } from "./keys.ts"
import { shouldRetry } from "./query-policy.ts"
import type { components } from "./schema.d.ts"
import { unwrapList } from "./unwrap.ts"

export type Approval = components["schemas"]["ApprovalResponse"]

export type ApprovalView = "pending" | "decided"

export function approvalListQueryOptions(status: ApprovalView) {
	return queryOptions({
		queryKey: queryKeys.approvals.list(status),
		queryFn: async ({ signal }) =>
			unwrapList(await api.GET("/approvals", { params: { query: { status } }, signal })),
		retry: shouldRetry,
	})
}

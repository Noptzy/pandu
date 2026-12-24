import { useQuery } from "@tanstack/react-query"
import { approvalListQueryOptions } from "@web/libs/api"
import { toDecidedRows } from "../_data/chat-rows.ts"

export function useDecided() {
	const decided = useQuery(approvalListQueryOptions("decided")).data ?? []
	return { decided, rows: toDecidedRows(decided, new Date()) }
}

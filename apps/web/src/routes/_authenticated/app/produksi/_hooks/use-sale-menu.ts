import { useQuery } from "@tanstack/react-query"
import { menuOptionsQueryOptions } from "../_apis/menu.ts"
import { describeFailure } from "../_data/load-failure.ts"
import { useProductionSearch } from "./use-production-search.ts"

export function useSaleMenu() {
	const query = useQuery(menuOptionsQueryOptions())
	const { openTab } = useProductionSearch()
	const items = query.data ?? []
	const loaded = items.length > 0 ? "ready" : "empty"
	const pending = query.isError ? "failed" : "loading"
	return {
		status: query.data ? loaded : pending,
		items,
		failure: describeFailure(query.error),
		isRetrying: query.isFetching,
		retry: () => void query.refetch(),
		openMenuTab: () => void openTab("menu"),
	}
}

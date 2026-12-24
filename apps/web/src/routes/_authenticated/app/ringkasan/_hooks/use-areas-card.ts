import { useQuery } from "@tanstack/react-query"
import { watchlistQueryOptions } from "@web/libs/api"
import { useBusinessArea } from "../../_hooks/use-business-area.ts"
import { areasTitle, ownAreaRow, watchlistRows } from "../_data/area-rows.ts"

export function useAreasCard() {
	const watchlist = useQuery(watchlistQueryOptions())
	const { business, areas, profile, area } = useBusinessArea()
	const items = watchlist.data ?? []
	const own = area ? [ownAreaRow(area, areas.data?.length ?? 0, profile)] : []
	const rows = [...own, ...watchlistRows(items)]
	const queries = [business, areas, watchlist]
	const hasFailed = queries.some((query) => query.isError && !query.data)
	const isLoading = !hasFailed && queries.some((query) => query.isPending)
	const isSettled = !hasFailed && !isLoading
	return {
		title: areasTitle(items.length, own.length > 0),
		rows: isSettled ? rows : [],
		isLoading,
		hasFailed,
		isEmpty: isSettled && rows.length === 0,
		retry: () => {
			for (const query of queries) if (query.isError) void query.refetch()
		},
	}
}

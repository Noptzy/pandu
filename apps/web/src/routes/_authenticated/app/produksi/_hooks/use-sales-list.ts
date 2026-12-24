import { useQuery } from "@tanstack/react-query"
import { useEffect } from "react"
import { duplicatesQueryOptions, salesListQueryOptions } from "../_apis/sales.ts"
import { formatCount } from "../_data/format.ts"
import { describeFailure } from "../_data/load-failure.ts"
import { toPagerProps } from "../_data/pager-view.ts"
import { SALES_PAGE_SIZE, toSaleRow } from "../_data/sale-view.ts"
import { useProductionSearch } from "./use-production-search.ts"

export function useSalesList() {
	const { search, patch } = useProductionSearch()
	const page = search.halaman ?? 1
	const query = useQuery(salesListQueryOptions({ page, pageSize: SALES_PAGE_SIZE }))
	const duplicates = useQuery(duplicatesQueryOptions())
	const duplicateIds = new Set(duplicates.data?.rows.map((sale) => sale.id))
	const items = query.data?.data ?? []
	const meta = query.data?.meta
	const isOvershot =
		meta !== undefined && !query.isPlaceholderData && items.length === 0 && meta.page > 1
	useEffect(() => {
		if (isOvershot) void patch({ halaman: undefined })
	}, [isOvershot, patch])
	const goTo = (next: number) => void patch({ halaman: next === 1 ? undefined : next })
	const loaded = items.length > 0 ? "ready" : "empty"
	const pending = query.isError ? "failed" : "loading"
	return {
		status: meta ? loaded : pending,
		subtitle: meta?.totalItems
			? `${formatCount(meta.totalItems)} baris, yang terbaru di atas`
			: "Catatan barang yang sudah terjual",
		rows: items.map((sale) => toSaleRow(sale, duplicateIds)),
		pager: meta ? toPagerProps(meta, items.length, "penjualan", goTo) : null,
		failure: describeFailure(query.error),
		isRetrying: query.isFetching,
		retry: () => void query.refetch(),
	}
}

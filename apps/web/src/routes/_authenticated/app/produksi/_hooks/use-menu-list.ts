import { useQuery } from "@tanstack/react-query"
import { useEffect } from "react"
import { menuListQueryOptions } from "../_apis/menu.ts"
import { describeFailure } from "../_data/load-failure.ts"
import { menuListQuery, toMenuRow } from "../_data/menu-view.ts"
import { toPagerProps } from "../_data/pager-view.ts"
import { useProductionSearch } from "./use-production-search.ts"

export function useMenuList() {
	const { search, patch } = useProductionSearch()
	const query = useQuery(menuListQueryOptions(menuListQuery(search)))
	const items = query.data?.data ?? []
	const meta = query.data?.meta
	const isOvershot =
		meta !== undefined && !query.isPlaceholderData && items.length === 0 && meta.page > 1
	useEffect(() => {
		if (isOvershot) void patch({ halaman: undefined })
	}, [isOvershot, patch])
	const goTo = (page: number) => void patch({ halaman: page === 1 ? undefined : page })
	const loaded = items.length > 0 ? "ready" : "empty"
	const pending = query.isError ? "failed" : "loading"
	return {
		status: meta ? loaded : pending,
		rows: items.map(toMenuRow),
		pager: meta ? toPagerProps(meta, items.length, "menu", goTo) : null,
		isFiltered: Boolean(search.q || search.kategori),
		failure: describeFailure(query.error),
		isRetrying: query.isFetching,
		retry: () => void query.refetch(),
	}
}

export type MenuList = ReturnType<typeof useMenuList>

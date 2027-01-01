import { useQuery } from "@tanstack/react-query"
import { type MouseEvent, useState } from "react"
import { menuOptionsQueryOptions } from "../_apis/menu.ts"
import { priorityQueryOptions } from "../_apis/production.ts"
import { asCategory, CATEGORY_LABELS } from "../_constants/menu-options.ts"
import { formatCount, formatLongDate } from "../_data/format.ts"
import { describeFailure } from "../_data/load-failure.ts"
import { describeWeights, toPriorityRow } from "../_data/priority-view.ts"
import { useProductionSearch } from "./use-production-search.ts"

export function usePriority() {
	const query = useQuery(priorityQueryOptions())
	const menu = useQuery(menuOptionsQueryOptions())
	const { openTab } = useProductionSearch()
	const [opened, setOpened] = useState<ReadonlySet<string>>(new Set())
	const data = query.data
	const categories = new Map(menu.data?.map((item) => [item.id, asCategory(item.category)]))
	const rows = (data?.items ?? []).map((item) => {
		const category = categories.get(item.menuItemId)
		return {
			...toPriorityRow(item, category && CATEGORY_LABELS[category]),
			isOpen: opened.has(item.menuItemId),
		}
	})
	const toggle = (id: string) =>
		setOpened((previous) => {
			const next = new Set(previous)
			if (!next.delete(id)) next.add(id)
			return next
		})
	const toggleFromRow = (id: string, event: MouseEvent<HTMLElement>) => {
		const isOwnControl = event.target instanceof Element && event.target.closest("button")
		if (!isOwnControl) toggle(id)
	}
	const madeCount = rows.filter((row) => row.isMade).length
	const skippedCount = rows.length - madeCount
	const summary =
		rows.length === 0
			? ""
			: skippedCount > 0
				? `${madeCount} menu perlu dibuat · ${skippedCount} tidak dibuat`
				: `${madeCount} menu perlu dibuat`
	return {
		isLoading: query.isPending,
		failure: !data && query.isError ? describeFailure(query.error) : null,
		isRetrying: query.isFetching,
		retry: () => {
			void query.refetch()
		},
		isEmpty: data !== undefined && rows.length === 0,
		hasTable: rows.length > 0,
		hasNoSales: data !== undefined && rows.length > 0 && data.salesRows === 0,
		summary,
		title: data ? `${formatLongDate(data.planDate)}: ${formatCount(data.totalQuantity)} porsi` : "",
		description: data
			? `Bobot ${describeWeights(data.preset)}, dari ${data.periodDays} hari penjualan. Klik menu untuk melihat hitungannya.`
			: "",
		rows,
		toggle,
		toggleFromRow,
		openWeights: () => openTab("bobot"),
		openSales: () => openTab("penjualan"),
		openMenu: () => openTab("menu"),
	}
}

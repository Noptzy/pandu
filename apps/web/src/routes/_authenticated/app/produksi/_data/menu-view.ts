import type { IconName } from "@web/components/ui"
import type { MenuItem, MenuListQuery } from "../_apis/menu.ts"
import {
	asCategory,
	CATEGORY_ICONS,
	CATEGORY_LABELS,
	DEFAULT_MENU_SORT,
	type MenuSort,
} from "../_constants/menu-options.ts"
import type { ProductionSearch } from "../_schema/search.ts"
import { formatCount, formatRate, formatRupiah, marginPercent } from "./format.ts"

export const MENU_PAGE_SIZE = 10

const SORTS: Record<MenuSort, Pick<MenuListQuery, "sort" | "order">> = {
	laku: { sort: "dailySales", order: "desc" },
	margin: { sort: "margin", order: "desc" },
	nama: { sort: "name", order: "asc" },
}

export function menuListQuery(search: ProductionSearch): MenuListQuery {
	return {
		search: search.q,
		category: search.kategori,
		...SORTS[search.urut ?? DEFAULT_MENU_SORT],
		page: search.halaman ?? 1,
		pageSize: MENU_PAGE_SIZE,
	}
}

export type MenuRowView = {
	item: MenuItem
	icon: IconName
	category: string
	price: string
	cost: string
	margin: string
	stock: string
	shelfLife: string
	dailySales: string
}

export function toMenuRow(item: MenuItem): MenuRowView {
	const category = asCategory(item.category)
	return {
		item,
		icon: CATEGORY_ICONS[category],
		category: CATEGORY_LABELS[category],
		price: formatRupiah(item.price),
		cost: formatRupiah(item.cost),
		margin: `${marginPercent(item.price, item.cost)}%`,
		stock: `${formatCount(item.stock)} ${item.unit}`,
		shelfLife: `${formatCount(item.shelfLifeDays)} hari`,
		dailySales: formatRate(item.dailySales),
	}
}

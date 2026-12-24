import { Input, Segmented, Select } from "@web/components/ui"
import {
	CATEGORY_FILTERS,
	SORT_OPTIONS,
} from "@web/routes/_authenticated/app/produksi/_constants/menu-options.ts"
import type { MenuFilters } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-filters.ts"
import type { ReactElement } from "react"

export function MenuToolbar(props: { filters: MenuFilters }): ReactElement {
	const { filters } = props
	return (
		<div className="flex flex-wrap items-center gap-2.5 px-5 py-3.5">
			<Input
				label="Cari menu"
				hideLabel
				type="search"
				icon="search"
				placeholder="Cari menu"
				value={filters.text}
				onChange={filters.changeText}
				className="min-w-[200px] max-w-80 flex-1 max-[640px]:max-w-none"
			/>
			<Segmented
				label="Kategori"
				items={CATEGORY_FILTERS}
				value={filters.category}
				onChange={filters.changeCategory}
				className="max-w-full overflow-x-auto [scrollbar-width:none] *:flex-none"
			/>
			<Select
				label="Urutkan"
				hideLabel
				icon="sort"
				name="urut"
				items={SORT_OPTIONS}
				value={filters.sort}
				onChange={filters.changeSort}
				placeholder="Urutkan"
				look="button"
				className="ml-auto gap-0 max-[860px]:ml-0"
			/>
		</div>
	)
}

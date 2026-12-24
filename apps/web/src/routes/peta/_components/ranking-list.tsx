import { Input, ListBox } from "@web/components/ui"
import type { ReactElement } from "react"
import { useRankingList } from "../_hooks/use-ranking-list.ts"
import { RankingEmpty } from "./ranking-empty.tsx"
import { RankingRow } from "./ranking-row.tsx"

export function RankingList(): ReactElement {
	const view = useRankingList()

	return (
		<>
			<div className="px-3 pb-1">
				<Input
					label={view.searchLabel}
					hideLabel
					icon="search"
					placeholder={view.searchPlaceholder}
					autoComplete="off"
					value={view.searchText}
					onChange={view.setSearchText}
					onKeyDown={view.submitSearch}
				/>
			</div>
			<div className="flex items-baseline justify-between gap-3 px-5 pt-3 pb-2">
				<h2 className="text-[14px]">{view.title}</h2>
				<span className="flex-none text-[12px] text-text-faint">{view.subtitle}</span>
			</div>
			{view.empty && (
				<RankingEmpty view={view.empty} clearLabel={view.clearLabel} onClear={view.clearSearch} />
			)}
			{!view.empty && (
				<ListBox
					label={view.title}
					selectedKey={view.selectedKey}
					onSelect={view.select}
					className="px-2 pb-3"
				>
					{view.rows.map((row) => (
						<RankingRow key={row.id} row={row} onHover={view.hover} />
					))}
				</ListBox>
			)}
		</>
	)
}

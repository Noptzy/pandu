import { LetterMark, ListBoxItem, ScorePill } from "@web/components/ui"
import type { ReactElement } from "react"
import type { RankingRowView } from "../_hooks/use-ranking-list.ts"

type RankingRowProps = {
	row: RankingRowView
	onHover: (areaId: number, hovering: boolean) => void
}

export function RankingRow(props: RankingRowProps): ReactElement {
	const row = props.row

	return (
		<ListBoxItem
			id={row.id}
			textValue={row.name}
			label={row.label}
			highlighted={row.isHot}
			onHoverChange={(hovering) => props.onHover(row.id, hovering)}
			className="grid grid-cols-[26px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2"
		>
			<LetterMark letter={String(row.rank)} tone="soft" />
			<span className="min-w-0">
				<span title={row.name} className="block truncate text-[14px] leading-5 font-semibold">
					{row.name}
				</span>
				<span className="block truncate text-[12px] leading-4 text-text-faint">{row.caption}</span>
			</span>
			<ScorePill ramp={row.ramp}>{row.value}</ScorePill>
		</ListBoxItem>
	)
}

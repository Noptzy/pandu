import type { ReactElement } from "react"
import type { SelectionSummaryView } from "../_data/side-panel-view.ts"
import { CardHeader } from "./card-header.tsx"

type SelectionSummaryProps = {
	summary: SelectionSummaryView
	sentence: string | undefined
	closeLabel: string
	onClose: () => void
}

export function SelectionSummary(props: SelectionSummaryProps): ReactElement {
	const summary = props.summary

	return (
		<>
			<CardHeader
				title={summary.title}
				subtitle={summary.rankLine}
				closeLabel={props.closeLabel}
				onClose={props.onClose}
			/>
			<p className="flex items-baseline gap-2 px-5 pt-3.5">
				<b className="text-[56px] leading-[56px] font-bold tracking-[-.04em] text-accent">
					{summary.value}
				</b>
				<span className="text-text-faint">{summary.unit}</span>
			</p>
			<p className="px-5 pt-2.5 pb-1 leading-[21px] text-text-muted [overflow-wrap:anywhere]">
				{summary.verdict && <b className="font-semibold text-text">{summary.verdict}.</b>}{" "}
				{props.sentence}
			</p>
		</>
	)
}

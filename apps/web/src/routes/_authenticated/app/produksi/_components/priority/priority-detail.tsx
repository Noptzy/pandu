import { TableRow } from "@web/components/ui"
import type { ContributionView } from "@web/routes/_authenticated/app/produksi/_data/priority-view.ts"
import type { ReactElement } from "react"
import { Cell } from "../list-table.tsx"

type PriorityDetailProps = {
	id: string
	entries: readonly ContributionView[]
}

export function PriorityDetail(props: PriorityDetailProps): ReactElement {
	return (
		<TableRow id={props.id}>
			<Cell colSpan={6} className="h-auto border-t-0 pb-[18px] whitespace-normal">
				<dl className="m-0 grid grid-cols-3 gap-x-8 gap-y-2 pl-14 text-[13px] max-[860px]:grid-cols-1 max-[860px]:pl-0">
					{props.entries.map((entry) => (
						<div key={entry.key} className="flex justify-between gap-3">
							<dt className="text-text-muted">{entry.label}</dt>
							<dd className="m-0 flex-none text-right">{entry.formula}</dd>
						</div>
					))}
				</dl>
			</Cell>
		</TableRow>
	)
}

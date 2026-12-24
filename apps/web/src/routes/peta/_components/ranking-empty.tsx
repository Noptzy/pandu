import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import type { RankingEmptyView } from "../_hooks/use-ranking-list.ts"

type RankingEmptyProps = {
	view: RankingEmptyView
	clearLabel: string
	onClear: () => void
}

export function RankingEmpty(props: RankingEmptyProps): ReactElement {
	return (
		<div
			role="status"
			className="grid justify-items-center gap-2 px-6 py-8 text-center [overflow-wrap:anywhere]"
		>
			<p className="text-[14px] font-semibold">{props.view.title}</p>
			<p className="text-[13px] text-text-muted">{props.view.hint}</p>
			{props.view.canClear && (
				<Button size="sm" onPress={props.onClear}>
					{props.clearLabel}
				</Button>
			)}
		</div>
	)
}

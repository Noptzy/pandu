import { Icon } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { COMPARE_COPY } from "./compare-copy.ts"
import { type CompareCell as CompareCellView, ROW_KIND, type RowKind } from "./compare-view.ts"
import { ScoreBar } from "./score-bar.tsx"

type CompareCellProps = {
	kind: RowKind
	cell: CompareCellView
}

export function CompareCell(props: CompareCellProps): ReactElement {
	const cell = props.cell

	if (props.kind === ROW_KIND.score) {
		return <span className="text-[24px] leading-8 font-bold text-accent">{cell.text}</span>
	}
	if (props.kind === ROW_KIND.factor) {
		return (
			<span className="flex items-center gap-2 max-[900px]:flex-col max-[900px]:items-start max-[900px]:gap-1">
				{cell.scale && (
					<ScoreBar
						scale={cell.scale}
						lead={cell.isBest}
						className="w-14 flex-none max-[900px]:w-full"
					/>
				)}
				<span
					className={cn("inline-flex items-center gap-1", cell.isBest && "font-bold text-accent")}
				>
					{cell.text}
					{cell.isBest && <Icon name="check" size={12} className="stroke-[2.6]" />}
					{cell.isBest && <span className="sr-only"> ({COMPARE_COPY.best})</span>}
				</span>
			</span>
		)
	}
	return <span className="[overflow-wrap:anywhere]">{cell.text}</span>
}

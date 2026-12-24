import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement, ReactNode } from "react"

export type ScoreRamp = 0 | 1 | 2 | 3 | 4

const scorePill = cva(
	"inline-grid h-7 min-w-[38px] place-items-center rounded-[2px_12px_2px_12px] px-2 text-[13px] font-bold",
	{
		variants: {
			ramp: {
				0: "bg-score-0 text-score-ink-0",
				1: "bg-score-1 text-score-ink-1",
				2: "bg-score-2 text-score-ink-2",
				3: "bg-score-3 text-score-ink-3",
				4: "bg-score-4 text-score-ink-4",
			},
		},
	},
)

type ScorePillProps = {
	ramp: ScoreRamp
	className?: string
	children: ReactNode
}

export function ScorePill(props: ScorePillProps): ReactElement {
	return (
		<span data-ramp={props.ramp} className={cn(scorePill({ ramp: props.ramp }), props.className)}>
			{props.children}
		</span>
	)
}

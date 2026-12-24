import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

type ScoreBarProps = {
	scale: string
	lead: boolean
	className?: string
}

export function ScoreBar(props: ScoreBarProps): ReactElement {
	return (
		<span
			aria-hidden="true"
			data-lead={props.lead || undefined}
			className={cn(
				"relative block h-1.5 overflow-hidden rounded-[3px] bg-surface-3",
				props.className,
			)}
		>
			<span
				className={cn(
					"absolute inset-0 origin-left rounded-[inherit] bg-score-2 dark:bg-score-3 plum:bg-score-3",
					props.lead && "bg-accent dark:bg-score-4 plum:bg-score-4",
				)}
				style={{ transform: props.scale }}
			/>
		</span>
	)
}

import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import type { DensityScoreChoice } from "../_data/density-card-view.ts"

type DensityScoresProps = {
	choices: readonly DensityScoreChoice[]
	onPick: (mode: string) => void
}

export function DensityScores(props: DensityScoresProps): ReactElement {
	return (
		<div className="flex gap-2">
			{props.choices.map((choice) => (
				<Button
					key={choice.mode}
					aria-label={choice.ariaLabel}
					onPress={() => props.onPick(choice.mode)}
					className="h-auto min-w-0 flex-1 justify-start rounded-[12px] border-border px-3 py-2.5 text-left"
				>
					<span className="grid min-w-0 gap-0.5">
						<span className="text-[12px] font-normal text-text-faint [overflow-wrap:anywhere]">
							{choice.label}
						</span>
						<b className="text-[20px] font-bold text-accent">{choice.value}</b>
					</span>
				</Button>
			))}
		</div>
	)
}

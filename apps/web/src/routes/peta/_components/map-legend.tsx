import type { ScoreRamp } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { useMapLegend } from "../_hooks/use-map-legend.ts"

const RAMP_BACKGROUND: Record<ScoreRamp, string> = {
	0: "bg-score-0",
	1: "bg-score-1",
	2: "bg-score-2",
	3: "bg-score-3",
	4: "bg-score-4",
}

const FRAME = [
	"absolute bottom-4 left-4 z-[6] w-[248px] rounded-[12px] border border-border bg-surface px-3 py-2.5 shadow-sm",
	"max-[900px]:top-[112px] max-[900px]:right-3 max-[900px]:bottom-auto max-[900px]:left-auto max-[900px]:w-[196px] max-[900px]:px-2.5 max-[900px]:py-2",
	"max-[900px]:[[data-compare-bar]~&]:hidden",
]

export function MapLegend(): ReactElement {
	const view = useMapLegend()

	return (
		<section aria-label={view.label} className={cn(FRAME)}>
			<p className="mb-2 text-[12px] leading-4 font-semibold max-[900px]:mb-1.5">{view.title}</p>
			<div aria-hidden="true" className="grid grid-cols-5 gap-0.5">
				{view.ramps.map((ramp) => (
					<span
						key={ramp}
						className={cn(
							"block h-2.5 first:rounded-l-[3px] last:rounded-r-[3px]",
							RAMP_BACKGROUND[ramp],
						)}
					/>
				))}
			</div>
			<div className="mt-1.5 flex justify-between gap-3 text-[11px] text-text-faint">
				<span className="whitespace-nowrap">{view.low}</span>
				<span className="whitespace-nowrap">{view.high}</span>
			</div>
		</section>
	)
}

import { ScoreBar } from "@web/components/features/area"
import type { ReactElement } from "react"
import type { ScoreStripView } from "./score-strip-view.ts"
import { SECTION_IDS } from "./section-ids.ts"

const STRIP =
	"plum scroll-mt-24 rounded-[28px] bg-background p-6 text-text shadow-lg min-[1001px]:rotate-2 max-[640px]:p-5"

export function ScoreStrip(props: { view: ScoreStripView }): ReactElement {
	const view = props.view
	return (
		<div id={SECTION_IDS.score} aria-live="polite" className={STRIP}>
			<b className="block text-[84px] leading-[84px] font-extrabold tracking-[-.055em]">
				{view.score}
			</b>
			<h2 className="mt-2 text-[22px] leading-7 font-extrabold tracking-[-.02em]">{view.name}</h2>
			<p className="mt-1 leading-[21px] text-text-muted">{view.text}</p>
			<ul className="m-0 mt-5 grid list-none gap-2.5 p-0">
				{view.factors.map((factor) => (
					<li
						key={factor.key}
						className="grid grid-cols-[132px_minmax(0,1fr)_28px] items-center gap-3 text-[13px]"
					>
						<span>{factor.label}</span>
						<ScoreBar scale={factor.scale} lead={factor.isLead} />
						<b className="text-right font-bold">{factor.value}</b>
					</li>
				))}
			</ul>
		</div>
	)
}

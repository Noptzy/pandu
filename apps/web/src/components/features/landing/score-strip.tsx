import { ScoreBar } from "@web/components/features/area"
import type { ReactElement } from "react"
import type { ScoreStripView } from "./score-strip-view.ts"
import { SECTION_IDS } from "./section-ids.ts"

const STRIP = [
	"plum col-span-full grid min-h-[146px] scroll-mt-24 grid-cols-[minmax(0,1fr)_minmax(0,1.6fr)] items-center gap-14 rounded-[4px_48px_4px_48px] bg-background px-10 py-7 text-text",
	"max-[1280px]:grid-cols-[minmax(0,.8fr)_minmax(0,2fr)] max-[1280px]:gap-7 max-[1280px]:px-7",
	"max-[1000px]:grid-cols-1 max-[1000px]:gap-9 max-[640px]:gap-5 max-[640px]:rounded-[4px_36px_4px_36px] max-[640px]:px-5 max-[640px]:py-6",
]

export function ScoreStrip(props: { view: ScoreStripView }): ReactElement {
	const view = props.view
	return (
		<div id={SECTION_IDS.score} aria-live="polite" className={STRIP.join(" ")}>
			<div className="flex items-center gap-[22px] max-[1280px]:gap-4">
				<b className="min-w-[2ch] text-[76px] leading-[76px] font-bold tracking-[-.045em] max-[640px]:text-[60px] max-[640px]:leading-[60px]">
					{view.score}
				</b>
				<div>
					<h2 className="text-[22px] leading-7 tracking-[-.018em]">{view.name}</h2>
					<p className="mt-0.5 leading-[21px] text-text-muted">{view.text}</p>
				</div>
			</div>
			<ul className="m-0 grid list-none grid-cols-2 gap-x-11 gap-y-3 p-0 max-[1280px]:gap-x-7 max-[640px]:grid-cols-1">
				{view.factors.map((factor) => (
					<li
						key={factor.key}
						className="grid grid-cols-[142px_minmax(0,1fr)_28px] items-center gap-3"
					>
						<span>{factor.label}</span>
						<ScoreBar scale={factor.scale} lead={factor.isLead} />
						<b className="text-right font-semibold">{factor.value}</b>
					</li>
				))}
			</ul>
		</div>
	)
}

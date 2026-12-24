import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import type { MethodView } from "../_hooks/use-method-drawer.ts"

const swatch = cva("size-3.5 flex-none rounded-[4px]", {
	variants: {
		ramp: {
			0: "bg-score-0",
			1: "bg-score-1",
			2: "bg-score-2",
			3: "bg-score-3",
			4: "bg-score-4",
		},
	},
})

type MethodWeightsProps = {
	view: MethodView
}

export function MethodWeights(props: MethodWeightsProps): ReactElement {
	return (
		<section className="grid min-w-0 gap-3">
			<div className="flex items-baseline justify-between gap-3">
				<h3 className="text-[15px]">{props.view.weightsTitle}</h3>
				<span className="flex-none text-[12px] text-text-faint">{props.view.weightsTotal}</span>
			</div>
			<ul className="m-0 grid list-none gap-3 p-0">
				{props.view.weights.map((row) => (
					<li key={row.key} className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-1">
						<span className="min-w-0 font-semibold">{row.name}</span>
						<span className="font-semibold">{row.value}</span>
						<span
							aria-hidden="true"
							className="col-span-full h-1.5 overflow-hidden rounded-[3px] bg-surface-3"
						>
							<span
								className="block h-full rounded-[inherit] bg-accent"
								style={{ width: row.barWidth }}
							/>
						</span>
						<small className="col-span-full text-[12px] text-text-faint">{row.hint}</small>
					</li>
				))}
			</ul>
			<ul className="m-0 grid list-none grid-cols-2 gap-x-4 gap-y-2 p-0 text-[13px] text-text-muted max-[900px]:grid-cols-1">
				{props.view.tiers.map((tier) => (
					<li key={tier.id} className="flex items-center gap-2">
						<span
							aria-hidden="true"
							data-ramp={tier.ramp}
							className={swatch({ ramp: tier.ramp })}
						/>
						{tier.text}
					</li>
				))}
			</ul>
			<p className="m-0 text-[13px] text-text-faint">{props.view.rankingNote}</p>
		</section>
	)
}

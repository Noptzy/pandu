import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import type { FactorView } from "./card-factors.ts"
import { ScoreBar } from "./score-bar.tsx"

const rowStyles = cva("grid items-center gap-x-3.5 gap-y-0.5 text-[14px]", {
	variants: {
		bar: {
			fixed: "grid-cols-[minmax(0,1fr)_96px_28px]",
			wide: "grid-cols-[minmax(0,1fr)_minmax(88px,.8fr)_28px]",
		},
	},
	defaultVariants: { bar: "fixed" },
})

type FactorRowProps = {
	factor: FactorView
	bar?: "fixed" | "wide"
}

export function FactorRow(props: FactorRowProps): ReactElement {
	const factor = props.factor

	return (
		<li className={rowStyles({ bar: props.bar })}>
			<span className="min-w-0 [overflow-wrap:anywhere]">{factor.label}</span>
			<ScoreBar scale={factor.scale} lead={factor.isLead} />
			<b className="text-right font-semibold">{factor.value}</b>
			<small className="col-span-full text-[12px] text-text-faint [overflow-wrap:anywhere]">
				{factor.detail}
			</small>
		</li>
	)
}

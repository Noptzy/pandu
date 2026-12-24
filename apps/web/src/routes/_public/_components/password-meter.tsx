import { FieldDescription } from "@web/components/ui"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import { usePasswordMeter } from "../_hooks/use-password-meter.ts"

const barStyles = cva("h-1 rounded-[2px] [transition:background-color_200ms_ease]", {
	variants: {
		tone: { 0: "bg-surface-3", 1: "bg-danger", 2: "bg-warn", 3: "bg-success" },
	},
})

export function PasswordMeter(): ReactElement {
	const view = usePasswordMeter()
	return (
		<>
			<div aria-hidden="true" data-level={view.level} className="grid grid-cols-3 gap-1">
				{view.bars.map((bar) => (
					<i key={bar.id} className={barStyles({ tone: bar.tone })} />
				))}
			</div>
			<FieldDescription live>{view.words}</FieldDescription>
		</>
	)
}

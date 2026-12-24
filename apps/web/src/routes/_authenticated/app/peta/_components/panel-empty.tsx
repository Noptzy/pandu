import { FOCUS_TARGET } from "@web/components/features/area"
import type { ReactElement } from "react"

type PanelEmptyProps = {
	title: string
	text: string
}

export function PanelEmpty(props: PanelEmptyProps): ReactElement {
	return (
		<div className="grid gap-1.5 px-5 py-7 [overflow-wrap:anywhere]">
			<h2
				tabIndex={-1}
				data-focus-target={FOCUS_TARGET.card}
				className="text-[16px] font-semibold outline-none"
			>
				{props.title}
			</h2>
			<p className="text-[14px] text-text-muted">{props.text}</p>
		</div>
	)
}

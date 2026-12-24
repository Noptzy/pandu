import type { ReactElement } from "react"
import type { MethodView } from "../_hooks/use-method-drawer.ts"

type MethodAssistantProps = {
	view: MethodView
}

export function MethodAssistant(props: MethodAssistantProps): ReactElement {
	return (
		<section className="grid min-w-0 gap-3">
			<h3 className="text-[15px]">{props.view.assistantTitle}</h3>
			<ul className="m-0 grid list-disc gap-2 pl-[18px] text-[14px] text-text-muted marker:text-accent">
				{props.view.assistantPoints.map((point) => (
					<li key={point.id}>{point.text}</li>
				))}
			</ul>
		</section>
	)
}

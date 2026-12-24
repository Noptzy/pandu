import type { ReactElement } from "react"
import type { MethodView } from "../_hooks/use-method-drawer.ts"

type MethodFactsProps = {
	view: MethodView
}

export function MethodFacts(props: MethodFactsProps): ReactElement {
	return (
		<section className="grid min-w-0 gap-3">
			<h3 className="text-[15px]">{props.view.dataTitle}</h3>
			<dl className="m-0 grid gap-3">
				{props.view.facts.map((fact) => (
					<div
						key={fact.id}
						className="grid grid-cols-[88px_minmax(0,1fr)] gap-3 text-[14px] max-[900px]:grid-cols-1 max-[900px]:gap-0.5"
					>
						<dt className="font-semibold">{fact.label}</dt>
						<dd className="m-0 min-w-0 text-text-muted">{fact.text}</dd>
					</div>
				))}
			</dl>
		</section>
	)
}

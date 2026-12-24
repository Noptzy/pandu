import { Button, Icon } from "@web/components/ui"
import type { ReactElement } from "react"
import type { CardProblemView } from "./problem-view.ts"

type CardProblemProps = {
	problem: CardProblemView
}

export function CardProblem(props: CardProblemProps): ReactElement {
	const problem = props.problem

	return (
		<div
			role="alert"
			className="mx-5 my-4 grid gap-3 rounded-lg border border-border bg-surface-2 p-4"
		>
			<div className="flex items-start gap-3">
				<Icon name="alert" size={20} className="mt-0.5 text-warn" />
				<div className="min-w-0 [overflow-wrap:anywhere]">
					<p className="text-[14px] font-semibold">{problem.title}</p>
					<p className="mt-0.5 text-[13px] text-text-muted">{problem.message}</p>
				</div>
			</div>
			<div className="flex flex-wrap gap-2">
				{problem.onRetry && (
					<Button size="sm" icon="refresh" onPress={problem.onRetry}>
						{problem.retryLabel}
					</Button>
				)}
				{problem.onReset && (
					<Button size="sm" variant="ghost" onPress={problem.onReset}>
						{problem.resetLabel}
					</Button>
				)}
			</div>
		</div>
	)
}

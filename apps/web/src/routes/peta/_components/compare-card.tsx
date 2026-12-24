import { CardProblem, CardSkeleton, CompareTable } from "@web/components/features/area"
import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { useCompare } from "../_hooks/use-compare.ts"
import { useExplainCompare } from "../_hooks/use-explain-compare.ts"
import { CardFooter } from "./card-footer.tsx"
import { CardHeader } from "./card-header.tsx"

export function CompareCard(): ReactElement {
	const view = useCompare()
	const content = view.view
	const explain = useExplainCompare(view.names, view.profile)

	return (
		<>
			<div className="min-h-0 flex-1 overflow-auto">
				<CardHeader
					title={view.heading.title}
					subtitle={view.heading.subtitle}
					closeLabel={view.closeLabel}
					onClose={view.close}
				/>
				{view.isLoading && <CardSkeleton label={view.loadingLabel} />}
				{view.problem && <CardProblem problem={view.problem} />}
				{content && (
					<>
						{content.summary && (
							<p className="px-5 pt-3 leading-[21px] text-text-muted [overflow-wrap:anywhere]">
								<b className="font-semibold text-text">{content.summary.lead}</b>
								{content.summary.rest}
							</p>
						)}
						<div className="px-5 py-4 max-[900px]:px-3">
							<CompareTable
								view={content}
								label={view.tableLabel}
								factorColumn={view.factorColumn}
								winnerLabel={view.winnerLabel}
								onRemove={view.remove}
							/>
						</div>
					</>
				)}
			</div>
			<CardFooter>
				<Button
					icon="chat"
					isDisabled={explain.disabled}
					onPress={explain.explain}
					className="flex-1"
				>
					{view.explainLabel}
				</Button>
				<Button variant="primary" icon="bookmark" onPress={view.save} className="flex-1">
					{view.saveLabel}
				</Button>
			</CardFooter>
		</>
	)
}

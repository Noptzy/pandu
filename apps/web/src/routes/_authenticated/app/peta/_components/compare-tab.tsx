import { CardProblem, CardSkeleton, CompareTable } from "@web/components/features/area"
import { Button } from "@web/components/ui"
import { CardFooter } from "@web/routes/peta/_components/card-footer.tsx"
import type { ReactElement } from "react"
import { useCompareTab } from "../_hooks/use-compare-tab.ts"
import { PanelEmpty } from "./panel-empty.tsx"

export function CompareTab(): ReactElement {
	const view = useCompareTab()

	return (
		<>
			<div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto">
				{view.empty && <PanelEmpty title={view.empty.title} text={view.empty.text} />}
				{view.isLoading && <CardSkeleton label={view.loadingLabel} />}
				{view.problem && <CardProblem problem={view.problem} />}
				{view.table && (
					<div>
						<CompareTable
							view={view.table}
							label={view.tableLabel}
							factorColumn={view.factorColumn}
							winnerLabel={view.winnerLabel}
							onRemove={view.remove}
						/>
					</div>
				)}
			</div>
			{view.table && (
				<CardFooter>
					<Button icon="chat" onPress={view.ask} className="flex-1">
						{view.askLabel}
					</Button>
				</CardFooter>
			)}
		</>
	)
}

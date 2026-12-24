import {
	CardProblem,
	CardSection,
	CardSkeleton,
	DENSITY_CARD_COPY,
	ReasonsList,
} from "@web/components/features/area"
import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { useAreaDensityCard } from "../_hooks/use-area-density-card.ts"
import { CardFooter } from "./card-footer.tsx"
import { DensityScores } from "./density-scores.tsx"
import { SelectionSummary } from "./selection-summary.tsx"

type AreaDensityCardProps = {
	areaId: number
}

export function AreaDensityCard(props: AreaDensityCardProps): ReactElement {
	const view = useAreaDensityCard(props.areaId)
	const body = view.body

	return (
		<>
			<div className="min-h-0 flex-1 overflow-auto">
				{view.header && (
					<SelectionSummary
						summary={view.header}
						sentence={body?.sentence}
						closeLabel={view.closeLabel}
						onClose={view.close}
					/>
				)}
				{view.isLoading && <CardSkeleton label={view.loadingLabel} />}
				{view.problem && <CardProblem problem={view.problem} />}
				{body && (
					<>
						<div className="divide-y divide-border">
							<CardSection title={DENSITY_CARD_COPY.scoresTitle}>
								<DensityScores choices={view.scores} onPick={view.showScore} />
							</CardSection>
							<ReasonsList
								title={DENSITY_CARD_COPY.competitorsTitle}
								items={body.competitorLines}
								tone="reason"
							/>
						</div>
						<p className="px-5 pb-4 text-[12px] text-text-faint">{DENSITY_CARD_COPY.source}</p>
					</>
				)}
			</div>
			<CardFooter>
				<Button variant="primary" onPress={view.showProfile} className="flex-1">
					{view.primaryLabel}
				</Button>
			</CardFooter>
		</>
	)
}

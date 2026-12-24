import {
	AREA_CARD_COPY,
	CardProblem,
	CardSection,
	CardSkeleton,
	FactorRow,
	ReasonsList,
} from "@web/components/features/area"
import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { useAreaCard } from "../_hooks/use-area-card.ts"
import { CardFooter } from "./card-footer.tsx"
import { SelectionSummary } from "./selection-summary.tsx"

type AreaCardProps = {
	areaId: number
}

export function AreaCard(props: AreaCardProps): ReactElement {
	const view = useAreaCard(props.areaId)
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
							{body.factors && (
								<CardSection title={body.factors.title}>
									<ul className="m-0 grid list-none gap-3 p-0">
										{body.factors.items.map((factor) => (
											<FactorRow key={factor.key} factor={factor} />
										))}
									</ul>
								</CardSection>
							)}
							{body.reasons && (
								<ReasonsList title={body.reasons.title} items={body.reasons.items} tone="reason" />
							)}
							{body.risks && (
								<ReasonsList title={body.risks.title} items={body.risks.items} tone="risk" />
							)}
						</div>
						<p className="px-5 pb-4 text-[12px] text-text-faint">{AREA_CARD_COPY.source}</p>
					</>
				)}
			</div>
			<CardFooter>
				<Button
					icon={view.compare.icon}
					aria-pressed={view.compare.pressed}
					onPress={view.compare.toggle}
					className="flex-1"
				>
					{view.compare.label}
				</Button>
				<Button variant="primary" icon="bookmark" onPress={view.save.open} className="flex-1">
					{view.save.label}
				</Button>
			</CardFooter>
		</>
	)
}

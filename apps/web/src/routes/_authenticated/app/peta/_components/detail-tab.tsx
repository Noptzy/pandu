import {
	AREA_CARD_COPY,
	CardProblem,
	CardSection,
	CardSkeleton,
	FactorRow,
	FOCUS_TARGET,
	ReasonsList,
} from "@web/components/features/area"
import { Button } from "@web/components/ui"
import { CardFooter } from "@web/routes/peta/_components/card-footer.tsx"
import { PanelPrompt } from "@web/routes/peta/_components/panel-prompt.tsx"
import type { ReactElement } from "react"
import { DETAIL_COPY } from "../_constants/dashboard-copy.ts"
import { useDetailTab } from "../_hooks/use-detail-tab.ts"
import { PanelEmpty } from "./panel-empty.tsx"

export function DetailTab(): ReactElement {
	const view = useDetailTab()
	const { header, body } = view

	return (
		<>
			<div className="min-h-0 flex-1 overflow-auto">
				{view.isDeciding && <CardSkeleton label={AREA_CARD_COPY.loading} />}
				{view.isEmpty && <PanelEmpty title={DETAIL_COPY.emptyTitle} text={DETAIL_COPY.emptyText} />}
				{view.missing && <PanelPrompt prompt={view.missing} />}
				{header && (
					<div className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 px-5 pt-5">
						<div className="min-w-0 [overflow-wrap:anywhere]">
							<h2
								tabIndex={-1}
								aria-live="polite"
								data-focus-target={FOCUS_TARGET.card}
								className="text-[22px] leading-7 font-bold"
							>
								{header.title}
							</h2>
							<p className="text-[13px] text-text-muted">{header.subtitle}</p>
						</div>
						<div className="text-right">
							<b className="text-[40px] leading-10 font-bold tracking-[-0.03em] text-accent">
								{header.score}
							</b>
							<span className="block text-[12px] text-text-faint">{header.unit}</span>
						</div>
					</div>
				)}
				{header && body && (
					<p className="px-5 pt-3 pb-1 leading-[21px] text-text-muted [overflow-wrap:anywhere]">
						<b className="font-semibold text-text">{header.verdict}.</b> {body.sentence}
					</p>
				)}
				{view.isLoading && <CardSkeleton label={AREA_CARD_COPY.loading} />}
				{view.problem && <CardProblem problem={view.problem} />}
				{body && (
					<div className="divide-y divide-border">
						{body.factors.length > 0 && (
							<CardSection title={AREA_CARD_COPY.factorsTitle}>
								<ul className="m-0 grid list-none gap-3 p-0">
									{body.factors.map((factor) => (
										<FactorRow key={factor.key} factor={factor} bar="wide" />
									))}
								</ul>
							</CardSection>
						)}
						{body.reasons.length > 0 && (
							<ReasonsList title={AREA_CARD_COPY.reasonsTitle} items={body.reasons} tone="reason" />
						)}
						{body.risks.length > 0 && (
							<ReasonsList title={AREA_CARD_COPY.risksTitle} items={body.risks} tone="risk" />
						)}
						<p className="px-5 py-4 text-[12px] text-text-faint">{AREA_CARD_COPY.source}</p>
					</div>
				)}
			</div>
			{header && (
				<CardFooter>
					<Button
						icon={view.compare.icon}
						aria-pressed={view.compare.pressed}
						onPress={view.compare.toggle}
						className="flex-1"
					>
						{view.compare.label}
					</Button>
					<Button
						variant="primary"
						icon={view.save.icon}
						isDisabled={view.save.disabled}
						isPending={view.save.pending}
						onPress={view.save.press}
						className="flex-1"
					>
						{view.save.label}
					</Button>
				</CardFooter>
			)}
		</>
	)
}

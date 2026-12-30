import { DASHBOARD_CARD, LIME_CTA, PILL } from "@web/components/layout"
import { ButtonLink, Card, LoadingLines, StateBox } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { SUMMARY_COPY } from "../_constants/summary-copy.ts"
import { DESTINATIONS } from "../_data/destinations.ts"
import { usePlanCard } from "../_hooks/use-plan-card.ts"
import { PlanFooter } from "./plan-footer.tsx"
import { PlanRows } from "./plan-rows.tsx"

export function PlanCard(): ReactElement {
	const view = usePlanCard()
	return (
		<Card className={cn(DASHBOARD_CARD, "flex min-w-0 flex-col")}>
			{view.isLoading && <LoadingLines label={SUMMARY_COPY.loadingPlan} />}
			{view.hasFailed && (
				<StateBox
					role="alert"
					title={SUMMARY_COPY.planFailed}
					onRetry={view.retry}
					isRetrying={view.isRetrying}
				/>
			)}
			{view.prompt && (
				<StateBox title={view.prompt.title} text={view.prompt.text}>
					<ButtonLink
						variant="primary"
						className={cn(PILL, LIME_CTA)}
						{...DESTINATIONS[view.prompt.to]}
					>
						{view.prompt.action}
					</ButtonLink>
				</StateBox>
			)}
			{view.card && (
				<section aria-labelledby="plan-title" className="flex flex-1 flex-col">
					<div className="px-7 pt-7 pb-3 max-[640px]:px-4 max-[640px]:pt-5">
						<h3
							id="plan-title"
							className="text-[26px] leading-8 font-extrabold tracking-[-.03em] max-[640px]:text-[22px] max-[640px]:leading-7"
						>
							{view.card.title}
						</h3>
						<p className="mt-0.5 text-text-muted">{view.card.subtitle}</p>
					</div>
					<PlanRows rows={view.card.rows} />
					<PlanFooter
						note={view.card.note}
						day={view.card.day}
						isUsed={view.isUsed}
						isSending={view.isSending}
						onUse={view.use}
					/>
				</section>
			)}
		</Card>
	)
}

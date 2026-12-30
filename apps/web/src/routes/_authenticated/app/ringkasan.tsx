import { createFileRoute } from "@tanstack/react-router"
import { ApprovalCard } from "@web/components/features/approval"
import { Page, PageHead, PILL } from "@web/components/layout"
import { ButtonLink } from "@web/components/ui"
import type { ReactElement } from "react"
import { AreasCard } from "./ringkasan/_components/areas-card.tsx"
import { PlanCard } from "./ringkasan/_components/plan-card.tsx"
import { SUMMARY_COPY } from "./ringkasan/_constants/summary-copy.ts"
import { DESTINATIONS } from "./ringkasan/_data/destinations.ts"
import { useSummaryPage } from "./ringkasan/_hooks/use-summary-page.ts"

export const Route = createFileRoute("/_authenticated/app/ringkasan")({
	component: SummaryPage,
})

function SummaryPage(): ReactElement {
	const view = useSummaryPage()
	return (
		<Page className="min-[1121px]:grid min-[1121px]:min-h-[min(100dvh,968px)] min-[1121px]:grid-rows-[auto_1fr]">
			<PageHead
				title={view.name}
				subtitle={view.today}
				actions={
					<ButtonLink icon="upload" className={PILL} {...DESTINATIONS.penjualan}>
						{SUMMARY_COPY.importSales}
					</ButtonLink>
				}
			/>
			<div className="grid grid-cols-[minmax(0,1.5fr)_minmax(360px,1fr)] gap-5 max-[1120px]:grid-cols-[minmax(0,1fr)]">
				<PlanCard />
				<div className="flex min-w-0 flex-col gap-5">
					{view.approval && (
						<ApprovalCard
							key={view.approval.id}
							approval={view.approval}
							announces
							onDecided={view.focusAreas}
							className="rounded-[28px] border-0 px-6 py-5 shadow-lg [&_:is(a,button)]:rounded-full"
							extra={
								<ButtonLink variant="ghost" size="sm" className={PILL} {...DESTINATIONS.asisten}>
									{SUMMARY_COPY.reason}
								</ButtonLink>
							}
						/>
					)}
					<AreasCard headingRef={view.areasRef} />
				</div>
			</div>
		</Page>
	)
}

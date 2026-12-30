import { Link } from "@tanstack/react-router"
import { DASHBOARD_CARD, PILL } from "@web/components/layout"
import { ButtonLink, Card, LoadingLines, linkStyles, ScorePill, StateBox } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, RefObject } from "react"
import { SUMMARY_COPY } from "../_constants/summary-copy.ts"
import type { AreaRow } from "../_data/area-rows.ts"
import { DESTINATIONS } from "../_data/destinations.ts"
import { useAreasCard } from "../_hooks/use-areas-card.ts"

function AreaItem(props: { row: AreaRow }): ReactElement {
	return (
		<li>
			<Link
				to="/app/peta"
				search={props.row.search}
				className={cn(
					"group grid h-full min-h-14 grid-cols-[minmax(0,1fr)_auto] items-center gap-3 rounded-[18px] border border-transparent bg-surface-2 px-3.5 py-2.5 text-text no-underline [transition:background-color_160ms_ease,border-color_160ms_ease] hover:border-border-strong",
					props.row.isOwn && "border-accent-line bg-accent-soft",
				)}
			>
				<span className="min-w-0">
					<b className="block font-semibold [overflow-wrap:anywhere]">{props.row.title}</b>
					<small className="block truncate text-[13px] text-text-faint">{props.row.detail}</small>
				</span>
				<ScorePill ramp={props.row.ramp}>{props.row.score}</ScorePill>
			</Link>
		</li>
	)
}

export function AreasCard(props: {
	headingRef: RefObject<HTMLHeadingElement | null>
}): ReactElement {
	const view = useAreasCard()
	return (
		<Card className={cn(DASHBOARD_CARD, "flex min-w-0 flex-col min-[1121px]:flex-1")}>
			<div className="flex items-center justify-between gap-4 px-6 pt-6 pb-3.5">
				<h3
					ref={props.headingRef}
					tabIndex={-1}
					className="text-[17px] leading-6 font-bold outline-none"
				>
					{view.title}
				</h3>
				{view.rows.length > 0 && (
					<Link {...DESTINATIONS.incaran} className={cn("relative flex-none", linkStyles)}>
						{SUMMARY_COPY.seeAll}
					</Link>
				)}
			</div>
			{view.isLoading && <LoadingLines label={SUMMARY_COPY.loadingAreas} />}
			{view.hasFailed && (
				<StateBox role="alert" title={SUMMARY_COPY.areasFailed} onRetry={view.retry} />
			)}
			{view.isEmpty && (
				<div className="grid justify-items-start gap-3 px-6 pb-6">
					<p className="text-text-muted">{SUMMARY_COPY.noAreas}</p>
					<ButtonLink className={PILL} {...DESTINATIONS.peta}>
						{SUMMARY_COPY.openMap}
					</ButtonLink>
				</div>
			)}
			{view.rows.length > 0 && (
				<ul className="m-0 grid list-none gap-2 px-6 pt-0 pb-6 max-[640px]:px-4 min-[1121px]:flex-1 min-[1121px]:content-start">
					{view.rows.map((row) => (
						<AreaItem key={row.key} row={row} />
					))}
				</ul>
			)}
		</Card>
	)
}

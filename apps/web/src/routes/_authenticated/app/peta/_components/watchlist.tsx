import { CardProblem, CardSkeleton } from "@web/components/features/area"
import { Button, IconButton, ScorePill } from "@web/components/ui"
import type { ReactElement } from "react"
import { WATCHLIST_COPY, WATCHLIST_FOCUS } from "../_constants/dashboard-copy.ts"
import { useWatchlistTab } from "../_hooks/use-watchlist-tab.ts"
import { PanelEmpty } from "./panel-empty.tsx"

export function Watchlist(): ReactElement {
	const view = useWatchlistTab()

	return (
		<div
			tabIndex={-1}
			data-focus-target={WATCHLIST_FOCUS}
			className="min-h-0 flex-1 overflow-auto outline-none"
		>
			{view.isLoading && <CardSkeleton label={view.loadingLabel} />}
			{view.problem && <CardProblem problem={view.problem} />}
			{view.isEmpty && (
				<PanelEmpty title={WATCHLIST_COPY.emptyTitle} text={WATCHLIST_COPY.emptyText} />
			)}
			{view.rows.length > 0 && (
				<ul className="m-0 list-none p-2">
					{view.rows.map((row) => (
						<li key={row.id} className="flex items-center gap-1 rounded-[12px] hover:bg-surface-2">
							<Button
								variant="ghost"
								onPress={() => view.open(row)}
								className="h-auto min-w-0 flex-1 border-0 hover:bg-transparent justify-between gap-3 rounded-[12px] px-3 py-2.5 text-left whitespace-normal text-text"
							>
								<span className="grid min-w-0 gap-0.5 [overflow-wrap:anywhere]">
									<b className="font-semibold">{row.areaName}</b>
									<span className="text-[13px] font-normal text-text-faint">{row.meta}</span>
								</span>
								<ScorePill ramp={row.ramp}>{row.score}</ScorePill>
							</Button>
							<IconButton
								icon="trash"
								aria-label={row.removeLabel}
								onPress={() => view.askRemove(row)}
								className="mr-2"
							/>
						</li>
					))}
				</ul>
			)}
		</div>
	)
}

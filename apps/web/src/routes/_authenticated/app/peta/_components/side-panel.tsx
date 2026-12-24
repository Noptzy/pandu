import { Button, IconButton, Segmented } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { PANEL_COPY } from "../_constants/dashboard-copy.ts"
import { useSidePanel } from "../_hooks/use-side-panel.ts"
import { CompareTab } from "./compare-tab.tsx"
import { DetailTab } from "./detail-tab.tsx"
import { Watchlist } from "./watchlist.tsx"

const FRAME = [
	"absolute top-4 right-4 bottom-4 z-10 flex w-[384px] flex-col overflow-hidden rounded-lg border border-border bg-surface shadow-lg",
	"[transition:width_300ms_var(--ease-drawer)]",
	"max-[860px]:top-auto max-[860px]:right-0 max-[860px]:bottom-0 max-[860px]:left-0 max-[860px]:h-[58%] max-[860px]:w-auto max-[860px]:rounded-t-[18px] max-[860px]:rounded-b-none",
]

const WIDE = "w-[min(660px,calc(100%-348px))] max-[860px]:w-auto"

const TAB_BODY = { rincian: DetailTab, incaran: Watchlist, banding: CompareTab }

export function SidePanel(): ReactElement {
	const view = useSidePanel()
	const Body = TAB_BODY[view.tab]

	return (
		<>
			<aside
				aria-label={PANEL_COPY.label}
				data-wide={view.isWide || undefined}
				data-closed={view.closed || undefined}
				className={cn(FRAME, view.isWide && WIDE, view.closed && "max-[860px]:hidden")}
			>
				<div className="flex flex-none items-center gap-2 border-b border-border p-3">
					<div className="min-w-0 flex-1">
						<Segmented
							mode="tab"
							full
							label={PANEL_COPY.tabsLabel}
							value={view.tab}
							onChange={view.changeTab}
							items={view.tabs.map((tab) => ({
								id: tab.id,
								label: (
									<>
										{`${tab.label} `}
										{tab.count && <span className="font-medium text-text-faint">{tab.count}</span>}
									</>
								),
							}))}
							className="[&_[role=tab]]:px-2"
						/>
					</div>
					<IconButton
						icon="x"
						aria-label={PANEL_COPY.close}
						onPress={view.close}
						className="hidden max-[860px]:grid"
					/>
				</div>
				<Body />
			</aside>
			{view.closed && (
				<Button
					icon="panel"
					onPress={view.reopen}
					className="absolute bottom-3 left-1/2 z-10 hidden -translate-x-1/2 shadow-md max-[860px]:inline-flex"
				>
					{PANEL_COPY.reopen}
				</Button>
			)}
		</>
	)
}

import { AreaMap } from "@web/components/features/map"
import type { ReactElement } from "react"
import { useDashboardMap } from "../_hooks/use-dashboard-map.ts"

export function DashboardMap(): ReactElement {
	const view = useDashboardMap()

	return (
		<>
			<div className="absolute inset-0">
				<AreaMap {...view.map} />
			</div>
			{view.note && (
				<p
					role="status"
					className="absolute top-4 left-1/2 z-[5] -translate-x-1/2 rounded-[10px] border border-border-strong bg-surface px-3 py-2 text-[13px] text-text-muted shadow-sm max-[860px]:top-[84px] max-[860px]:w-[calc(100%-24px)]"
				>
					{view.note}
				</p>
			)}
		</>
	)
}

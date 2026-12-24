import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { PAGE_COPY } from "../_constants/dashboard-copy.ts"
import { DashboardMap } from "./dashboard-map.tsx"
import { MapTools } from "./map-tools.tsx"
import { RemoveDialog } from "./remove-dialog.tsx"
import { SidePanel } from "./side-panel.tsx"

const STAGE = [
	"relative isolate h-dvh min-h-[520px] overflow-hidden bg-background",
	"max-[860px]:h-[calc(100dvh-120px)]",
	"[&_.maplibregl-ctrl-bottom-left]:bottom-[112px]! [&_.maplibregl-ctrl-bottom-left]:left-1.5!",
	"[&_.maplibregl-ctrl-bottom-right]:right-[404px]! has-[[data-wide]]:[&_.maplibregl-ctrl-bottom-right]:right-[min(676px,calc(100%-332px))]!",
	"max-[860px]:[&_.maplibregl-ctrl-bottom-right]:right-0! max-[860px]:[&_.maplibregl-ctrl-bottom-right]:bottom-[58%]!",
	"max-[860px]:has-[[data-closed]]:[&_.maplibregl-ctrl-bottom-right]:bottom-0!",
]

export function DashboardPage(): ReactElement {
	return (
		<>
			<section aria-label={PAGE_COPY.mapLabel} className={cn(STAGE)}>
				<DashboardMap />
				<MapTools />
				<SidePanel />
			</section>
			<RemoveDialog />
		</>
	)
}

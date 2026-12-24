import { cn } from "@web/libs/clsx"
import { type ReactElement, Suspense } from "react"
import { useAssistantMap } from "../_hooks/use-assistant-map.ts"
import { useDefaultSelection } from "../_hooks/use-default-selection.ts"
import { useForwardedTab } from "../_hooks/use-forwarded-tab.ts"
import { usePetaPage } from "../_hooks/use-peta-page.ts"
import { AccountPromptDialog } from "./account-prompt-dialog.tsx"
import { AssistantPanel } from "./assistant-panel.tsx"
import { CompareBar } from "./compare-bar.tsx"
import { LayersPopover } from "./layers-popover.tsx"
import { LeftPanel } from "./left-panel.tsx"
import { MapLegend } from "./map-legend.tsx"
import { MethodDrawer } from "./method-drawer.tsx"
import { PetaMap } from "./peta-map.tsx"
import { RankingList } from "./ranking-list.tsx"
import { SidePanel } from "./side-panel.tsx"
import { Topbar } from "./topbar.tsx"

const STAGE = [
	"relative min-h-0 min-w-0 bg-background [&_.maplibregl-ctrl-bottom-left]:bottom-[104px]! [&_.maplibregl-ctrl-bottom-left]:left-1.5!",
	"max-[900px]:[&_.maplibregl-ctrl-bottom-left]:bottom-[calc(42dvh+8px)]!",
]

export function PetaPage(): ReactElement {
	const view = usePetaPage()
	useDefaultSelection()
	useForwardedTab()
	useAssistantMap()

	return (
		<>
			<div className="grid h-dvh grid-cols-[384px_minmax(0,1fr)] grid-rows-[64px_minmax(0,1fr)] overflow-hidden max-[1180px]:grid-cols-[336px_minmax(0,1fr)] max-[900px]:grid-cols-1 max-[900px]:grid-rows-[56px_minmax(0,1fr)]">
				<Topbar />
				<LeftPanel assistant={<AssistantPanel />}>
					<RankingList />
				</LeftPanel>
				<main id="peta" className={cn(STAGE)}>
					<Suspense fallback={null}>
						<PetaMap />
						<LayersPopover />
					</Suspense>
					<CompareBar />
					<MapLegend />
					<SidePanel />
				</main>
			</div>
			<AccountPromptDialog />
			<MethodDrawer
				open={view.methodOpen}
				onOpenChange={view.setMethodOpen}
				profile={view.methodProfile}
			/>
		</>
	)
}

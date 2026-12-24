import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { PANEL_KIND, type PanelKind } from "../_constants/panel-kind.ts"
import { useSidePanel } from "../_hooks/use-side-panel.ts"
import { AreaCard } from "./area-card.tsx"
import { AreaDensityCard } from "./area-density-card.tsx"
import { CompareCard } from "./compare-card.tsx"
import { PanelPrompt } from "./panel-prompt.tsx"

const FRAME = [
	"absolute top-4 right-4 z-[8] flex max-h-[calc(100%-64px)] w-[384px] max-w-[calc(100%-32px)] flex-col overflow-hidden rounded-lg border border-border bg-surface shadow-lg",
	"[transition:opacity_220ms_var(--ease-out),translate_220ms_var(--ease-out)] starting:translate-y-2 starting:opacity-0",
	"max-[900px]:fixed max-[900px]:top-auto max-[900px]:right-0 max-[900px]:bottom-0 max-[900px]:left-0 max-[900px]:z-30",
	"max-[900px]:max-h-[min(76dvh,calc(100dvh-256px))] max-[900px]:w-auto max-[900px]:max-w-none max-[900px]:rounded-t-[20px] max-[900px]:rounded-b-none",
]

const FRAME_BY_KIND: Record<PanelKind, string> = {
	[PANEL_KIND.empty]: "max-[900px]:hidden",
	[PANEL_KIND.missing]: "",
	[PANEL_KIND.detail]: "",
	[PANEL_KIND.compare]: "min-[901px]:w-[min(640px,calc(100%-32px))]",
}

export function SidePanel(): ReactElement {
	const view = useSidePanel()

	return (
		<aside
			aria-label={view.label}
			data-panel={view.kind}
			className={cn(FRAME, FRAME_BY_KIND[view.kind])}
		>
			{view.prompt && <PanelPrompt prompt={view.prompt} />}
			{view.areaCard && <AreaCard areaId={view.areaCard.id} />}
			{view.densityCard && <AreaDensityCard areaId={view.densityCard.id} />}
			{view.showCompare && <CompareCard />}
		</aside>
	)
}

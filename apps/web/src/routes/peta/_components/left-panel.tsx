import { IconButton, PanelTabs } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { PANEL_FRAME } from "../_constants/frames.ts"
import { useLeftPanel } from "../_hooks/use-left-panel.ts"

type LeftPanelProps = {
	children: ReactNode
	assistant: ReactNode
}

export function LeftPanel(props: LeftPanelProps): ReactElement {
	const view = useLeftPanel()

	return (
		<aside
			aria-label="Jelajah kecamatan"
			className={cn(PANEL_FRAME, view.expanded && "max-[900px]:h-[82dvh]")}
		>
			<PanelTabs
				label={view.tabsLabel}
				value={view.tab}
				onChange={view.setTab}
				tabs={[
					{
						id: "jelajah",
						label: view.title,
						content: props.children,
					},
					{
						id: "asisten",
						label: view.assistantLabel,
						content: props.assistant,
					},
				]}
				trailing={
					<IconButton
						icon="down"
						aria-label={view.toggleLabel}
						aria-expanded={view.expanded}
						onPress={view.toggle}
						className={cn(
							"hidden max-[900px]:grid max-[900px]:rotate-180",
							view.expanded && "max-[900px]:rotate-0",
						)}
					/>
				}
			/>
		</aside>
	)
}

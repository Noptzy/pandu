import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { Tab, TabList, TabPanel, Tabs } from "react-aria-components"
import { groupStyles, itemStyles, SegmentPill } from "./segmented.tsx"

export type PanelTab = {
	id: string
	label: ReactNode
	content: ReactNode
}

type PanelTabsProps = {
	label: string
	tabs: readonly PanelTab[]
	value: string
	onChange: (id: string) => void
	trailing?: ReactNode
}

export function PanelTabs(props: PanelTabsProps): ReactElement {
	return (
		<Tabs
			selectedKey={props.value}
			onSelectionChange={(key) => props.onChange(String(key))}
			className="flex min-h-0 flex-1 flex-col"
		>
			<div className="flex items-center gap-2 p-3">
				<TabList aria-label={props.label} className={cn(groupStyles({ full: true }), "flex-1")}>
					{props.tabs.map((tab) => (
						<Tab key={tab.id} id={tab.id} className={itemStyles({ full: true })}>
							<SegmentPill isSelected={tab.id === props.value} />
							<span className="relative inline-flex items-center gap-1.5">{tab.label}</span>
						</Tab>
					))}
				</TabList>
				{props.trailing}
			</div>
			{props.tabs.map((tab) => (
				<TabPanel
					key={tab.id}
					id={tab.id}
					className="flex min-h-0 flex-1 flex-col overflow-auto outline-none data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:-outline-offset-2 data-[focus-visible]:outline-accent"
				>
					{tab.content}
				</TabPanel>
			))}
		</Tabs>
	)
}

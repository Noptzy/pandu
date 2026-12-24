import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { Tab, TabList, TabPanel, Tabs } from "react-aria-components"

export type LineTab = {
	readonly id: string
	readonly label: string
	readonly count?: number
}

type LineTabsProps = {
	label: string
	items: readonly LineTab[]
	value: string
	onChange: (id: string) => void
	trailing?: ReactNode
	className?: string
	barClassName?: string
	panelClassName?: string
	children: ReactNode
}

const TAB = [
	"relative inline-flex h-11 flex-none cursor-pointer items-center gap-1.5 text-[14px] font-semibold text-text-muted outline-none [transition:color_160ms_ease] hover:text-text",
	"data-[selected]:text-accent data-[selected]:after:absolute data-[selected]:after:inset-x-0 data-[selected]:after:bottom-0 data-[selected]:after:h-0.5 data-[selected]:after:bg-accent",
	"data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:-outline-offset-2 data-[focus-visible]:outline-accent",
]

export function LineTabs(props: LineTabsProps): ReactElement {
	return (
		<Tabs
			selectedKey={props.value}
			onSelectionChange={(key) => props.onChange(String(key))}
			className={props.className}
		>
			<div className={cn("flex items-center border-b border-border", props.barClassName)}>
				<TabList
					aria-label={props.label}
					className="flex min-w-0 flex-1 gap-6 overflow-x-auto [scrollbar-width:none]"
				>
					{props.items.map((item) => (
						<Tab key={item.id} id={item.id} className={cn(TAB)}>
							{item.label}
							{Boolean(item.count) && (
								<span className="text-[12px] font-semibold text-text-faint">{item.count}</span>
							)}
						</Tab>
					))}
				</TabList>
				{props.trailing}
			</div>
			<TabPanel
				key={props.value}
				id={props.value}
				className={cn(
					"outline-none data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:outline-offset-2 data-[focus-visible]:outline-accent",
					props.panelClassName,
				)}
			>
				{props.children}
			</TabPanel>
		</Tabs>
	)
}

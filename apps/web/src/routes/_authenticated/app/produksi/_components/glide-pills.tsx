import type { LineTab } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import { motion } from "motion/react"
import type { ReactElement, ReactNode } from "react"
import { Radio, RadioGroup, Tab, TabList, TabPanel, Tabs } from "react-aria-components"

const PILL_SPRING = { type: "spring", stiffness: 440, damping: 34 } as const

const PILL_ITEM = cn(
	"relative inline-flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-full px-3.5 text-[13px] font-semibold whitespace-nowrap text-text-muted outline-none transition-colors hover:text-text",
	"max-[640px]:h-7 max-[640px]:px-2.5 max-[640px]:text-[12px]",
	"data-[selected]:text-text data-[focus-visible]:outline-2 data-[focus-visible]:outline-offset-2 data-[focus-visible]:outline-accent",
)

function GlidePillBackdrop(props: { layoutId: string }): ReactElement {
	return (
		<motion.span
			layoutId={props.layoutId}
			transition={PILL_SPRING}
			className="absolute inset-0 rounded-full bg-surface shadow-[0_1px_2px_var(--shade-2)] dark:bg-border-strong"
		/>
	)
}

export type GlidePillOption = {
	readonly id: string
	readonly label: ReactNode
}

export function GlideRadioPills(props: {
	label: string
	layoutId: string
	items: readonly GlidePillOption[]
	value: string
	onChange: (value: string) => void
	className?: string
}): ReactElement {
	return (
		<RadioGroup
			aria-label={props.label}
			value={props.value}
			onChange={props.onChange}
			orientation="horizontal"
			className={cn(
				"inline-flex max-w-full flex-wrap items-center gap-0.5 rounded-full bg-surface-3 p-1 max-[640px]:w-full max-[640px]:rounded-2xl",
				props.className,
			)}
		>
			{props.items.map((item) => (
				<Radio key={item.id} value={item.id} className={PILL_ITEM}>
					{item.id === props.value && <GlidePillBackdrop layoutId={props.layoutId} />}
					<span className="relative z-10 inline-flex items-center gap-1.5">{item.label}</span>
				</Radio>
			))}
		</RadioGroup>
	)
}

const LINE_TAB = cn(
	"relative inline-flex h-11 flex-none cursor-pointer items-center gap-1.5 text-[14px] font-semibold text-text-muted outline-none [transition:color_160ms_ease] hover:text-text",
	"data-[selected]:text-accent data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:-outline-offset-2 data-[focus-visible]:outline-accent",
)

export function GlideTabs(props: {
	label: string
	layoutId: string
	items: readonly LineTab[]
	value: string
	onChange: (id: string) => void
	panelClassName?: string
	children: ReactNode
}): ReactElement {
	return (
		<Tabs selectedKey={props.value} onSelectionChange={(key) => props.onChange(String(key))}>
			<div className="flex items-center border-b border-border">
				<TabList
					aria-label={props.label}
					className="flex min-w-0 flex-1 gap-6 overflow-x-auto [scrollbar-width:none]"
				>
					{props.items.map((item) => (
						<Tab key={item.id} id={item.id} className={LINE_TAB}>
							{item.label}
							{Boolean(item.count) && (
								<span className="text-[12px] font-semibold text-text-faint">{item.count}</span>
							)}
							{item.id === props.value && (
								<motion.span
									layoutId={props.layoutId}
									transition={PILL_SPRING}
									className="absolute inset-x-0 bottom-0 h-0.5 bg-accent"
								/>
							)}
						</Tab>
					))}
				</TabList>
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

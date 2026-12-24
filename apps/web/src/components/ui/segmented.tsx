import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement, ReactNode } from "react"
import { Radio, RadioGroup, SharedElement, Tab, TabList, Tabs } from "react-aria-components"

export const groupStyles = cva("relative gap-0.5 rounded-[11px] bg-surface-3 p-[3px]", {
	variants: { full: { true: "flex", false: "inline-flex" } },
	defaultVariants: { full: false },
})

export const itemStyles = cva(
	[
		"relative inline-flex h-8 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-sm bg-transparent px-3.5 text-[13px] font-semibold text-text-muted outline-none hover:text-text",
		"pointer-coarse:before:absolute pointer-coarse:before:inset-x-0 pointer-coarse:before:-inset-y-1.5",
		"data-[selected]:text-text",
		"data-[focus-visible]:outline-2 data-[focus-visible]:outline-offset-2 data-[focus-visible]:outline-accent",
		"active:scale-[.97] motion-reduce:active:scale-100 [transition:color_160ms_ease,scale_140ms_var(--ease-out)]",
	],
	{
		variants: { full: { true: "flex-1", false: "" } },
		defaultVariants: { full: false },
	},
)

export const SELECTED_PILL =
	"absolute inset-0 rounded-sm bg-surface shadow-[0_1px_2px_var(--shade-2)] dark:bg-border-strong"

const INDICATOR = `${SELECTED_PILL} [transition:translate_220ms_var(--ease-in-out),width_220ms_var(--ease-in-out)] motion-reduce:transition-none`

export function SegmentPill(props: { isSelected: boolean }): ReactElement {
	return <SharedElement name="pill" isVisible={props.isSelected} className={INDICATOR} />
}

export type SegmentedItem = {
	id: string
	label: ReactNode
}

export type SegmentedProps = {
	label: string
	items: readonly SegmentedItem[]
	value: string
	onChange: (id: string) => void
	mode?: "radio" | "tab"
	full?: boolean
	className?: string
}

function RadioSegments(props: SegmentedProps): ReactElement {
	return (
		<RadioGroup
			aria-label={props.label}
			value={props.value}
			onChange={props.onChange}
			orientation="horizontal"
			className={cn(groupStyles({ full: props.full }), props.className)}
		>
			{props.items.map((item) => (
				<Radio key={item.id} value={item.id} className={itemStyles({ full: props.full })}>
					<SegmentPill isSelected={item.id === props.value} />
					<span className="relative inline-flex items-center gap-1.5">{item.label}</span>
				</Radio>
			))}
		</RadioGroup>
	)
}

function TabSegments(props: SegmentedProps): ReactElement {
	return (
		<Tabs selectedKey={props.value} onSelectionChange={(key) => props.onChange(String(key))}>
			<TabList
				aria-label={props.label}
				className={cn(groupStyles({ full: props.full }), props.className)}
			>
				{props.items.map((item) => (
					<Tab key={item.id} id={item.id} className={itemStyles({ full: props.full })}>
						<SegmentPill isSelected={item.id === props.value} />
						<span className="relative inline-flex items-center gap-1.5">{item.label}</span>
					</Tab>
				))}
			</TabList>
		</Tabs>
	)
}

const segmentsByMode = { radio: RadioSegments, tab: TabSegments }

export function Segmented(props: SegmentedProps): ReactElement {
	const Segments = segmentsByMode[props.mode ?? "radio"]
	return <Segments {...props} />
}

import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { ListBox as AriaListBox, ListBoxItem as AriaListBoxItem } from "react-aria-components"

type ListKey = string | number

type ListBoxProps = {
	label: string
	selectedKey?: ListKey | null
	onSelect?: (key: ListKey) => void
	className?: string
	children: ReactNode
}

function selectedKeysOf(key: ListKey | null | undefined): ListKey[] {
	return key === null || key === undefined ? [] : [key]
}

export function ListBox(props: ListBoxProps): ReactElement {
	return (
		<AriaListBox
			aria-label={props.label}
			selectionMode="single"
			selectedKeys={selectedKeysOf(props.selectedKey)}
			onSelectionChange={(keys) => {
				const [picked] = keys === "all" ? [] : keys
				const key = picked ?? props.selectedKey
				if (key !== null && key !== undefined) props.onSelect?.(key)
			}}
			className={cn("grid gap-0.5 outline-none", props.className)}
		>
			{props.children}
		</AriaListBox>
	)
}

type ListBoxItemProps = {
	id: ListKey
	textValue: string
	label?: string
	highlighted?: boolean
	onHoverChange?: (hovering: boolean) => void
	className?: string
	children: ReactNode
}

const itemStyles = [
	"cursor-pointer rounded-[12px] border-0 bg-transparent text-left",
	"[transition:background-color_140ms_var(--ease),box-shadow_140ms_var(--ease)]",
	"data-[hovered]:not-data-[selected]:bg-surface-2 data-[highlighted]:not-data-[selected]:bg-surface-2",
	"data-[selected]:bg-accent-soft data-[selected]:shadow-[inset_0_0_0_1px_var(--accent-line)]",
]

export function ListBoxItem(props: ListBoxItemProps): ReactElement {
	return (
		<AriaListBoxItem
			id={props.id}
			textValue={props.textValue}
			aria-label={props.label}
			data-highlighted={props.highlighted ? "true" : undefined}
			onHoverChange={props.onHoverChange}
			className={cn(itemStyles, props.className)}
		>
			{props.children}
		</AriaListBoxItem>
	)
}

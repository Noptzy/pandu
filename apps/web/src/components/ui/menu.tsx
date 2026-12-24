import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import {
	Button as AriaButton,
	Menu as AriaMenu,
	MenuItem as AriaMenuItem,
	MenuTrigger as AriaMenuTrigger,
	type Placement,
	Popover,
	Separator,
} from "react-aria-components"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"
import { POPOVER_PANEL } from "./popover.tsx"

type MenuProps = {
	label: string
	trigger: ReactNode
	triggerLabel: string
	triggerClassName?: string
	placement?: Placement
	className?: string
	children: ReactNode
}

type MenuItemProps = {
	label: string
	icon?: IconName
	isDisabled?: boolean
	onSelect: () => void
}

export function Menu(props: MenuProps): ReactElement {
	return (
		<AriaMenuTrigger>
			<AriaButton aria-label={props.triggerLabel} className={props.triggerClassName}>
				{props.trigger}
			</AriaButton>
			<Popover
				placement={props.placement ?? "bottom start"}
				offset={6}
				className={cn(POPOVER_PANEL, "min-w-[220px]", props.className)}
			>
				<AriaMenu aria-label={props.label} className="outline-none">
					{props.children}
				</AriaMenu>
			</Popover>
		</AriaMenuTrigger>
	)
}

export function MenuItem(props: MenuItemProps): ReactElement {
	return (
		<AriaMenuItem
			textValue={props.label}
			isDisabled={props.isDisabled}
			onAction={props.onSelect}
			className="flex min-h-[38px] w-full cursor-pointer items-center gap-2.5 rounded-sm px-2.5 text-[14px] outline-none pointer-coarse:min-h-11 data-[disabled]:cursor-default data-[disabled]:opacity-45 data-[focused]:bg-surface-2"
		>
			{props.icon && <Icon name={props.icon} className="text-text-faint" />}
			{props.label}
		</AriaMenuItem>
	)
}

export function MenuDivider(): ReactElement {
	return <Separator className="mx-1 my-1.5 h-px border-0 bg-border" />
}

import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { Dialog as AriaDialog, Popover as AriaPopover, DialogTrigger } from "react-aria-components"
import { Button } from "./button.tsx"
import type { IconName } from "./icon-paths.ts"

type PopoverProps = {
	label: string
	trigger: ReactNode
	triggerIcon?: IconName
	triggerClassName?: string
	className?: string
	children: ReactNode
}

export const POPOVER_PANEL = [
	"z-50 rounded-[12px] border border-border bg-surface p-1.5 text-text shadow-[0_12px_32px_var(--shade-2)] outline-none",
	"origin-(--trigger-anchor-point) [transition:opacity_180ms_var(--ease-out),scale_180ms_var(--ease-out)] starting:scale-[.97] starting:opacity-0 data-[exiting]:opacity-0",
]

export function Popover(props: PopoverProps): ReactElement {
	return (
		<DialogTrigger>
			<Button icon={props.triggerIcon} className={props.triggerClassName}>
				{props.trigger}
			</Button>
			<AriaPopover
				placement="bottom start"
				offset={6}
				className={cn(POPOVER_PANEL, props.className)}
			>
				<AriaDialog aria-label={props.label} className="outline-none">
					{props.children}
				</AriaDialog>
			</AriaPopover>
		</DialogTrigger>
	)
}

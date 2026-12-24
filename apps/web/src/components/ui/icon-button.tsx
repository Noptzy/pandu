import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import { Button as AriaButton, type ButtonProps as AriaButtonProps } from "react-aria-components"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"

export const TIP = [
	"after:pointer-events-none after:absolute after:top-[calc(100%+6px)] after:left-1/2 after:z-[60] after:-translate-x-1/2 after:scale-[.97] after:opacity-0",
	"after:origin-top after:rounded-[7px] after:bg-text after:px-[9px] after:py-[5px] after:text-[12px] after:leading-4 after:font-medium after:whitespace-nowrap after:text-background after:content-[attr(data-tip)]",
	"after:[transition:opacity_125ms_var(--ease-out),scale_125ms_var(--ease-out)] hover:after:scale-100 hover:after:opacity-100 hover:after:delay-[400ms]",
]

export const iconButtonStyles = cva(
	[
		"relative grid size-9 flex-none cursor-pointer place-items-center rounded-md border text-text-muted hover:bg-surface-2 hover:text-text",
		"active:scale-[.94] disabled:scale-100 disabled:cursor-default disabled:opacity-45 motion-reduce:active:scale-100",
		"pointer-coarse:before:absolute pointer-coarse:before:-inset-1",
		"[transition:background-color_160ms_ease,color_160ms_ease,scale_140ms_var(--ease-out)]",
	],
	{
		variants: {
			bordered: {
				true: "border-border-strong bg-surface",
				false: "border-transparent bg-transparent",
			},
			tip: { true: TIP, false: "" },
		},
		defaultVariants: { bordered: false, tip: false },
	},
)

export type IconButtonProps = Omit<AriaButtonProps, "className" | "children" | "aria-label"> & {
	"aria-label": string
	icon: IconName
	bordered?: boolean
	tip?: string
	className?: string
}

export function IconButton({
	icon,
	bordered,
	tip,
	className,
	...rest
}: IconButtonProps): ReactElement {
	return (
		<AriaButton
			{...rest}
			data-tip={tip}
			className={cn(iconButtonStyles({ bordered, tip: Boolean(tip) }), className)}
		>
			<Icon name={icon} />
		</AriaButton>
	)
}

import { cn } from "@web/libs/clsx"
import { cva, type VariantProps } from "class-variance-authority"
import type { ReactElement, ReactNode } from "react"
import { Button as AriaButton, type ButtonProps as AriaButtonProps } from "react-aria-components"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"

export const buttonStyles = cva(
	[
		"relative inline-flex cursor-pointer items-center justify-center gap-2 whitespace-nowrap border font-semibold no-underline",
		"active:scale-[.97] disabled:scale-100 disabled:cursor-default disabled:opacity-45",
		"pointer-coarse:before:absolute pointer-coarse:before:inset-x-0",
		"[transition:background-color_160ms_ease,border-color_160ms_ease,color_160ms_ease,scale_140ms_var(--ease-out)] motion-reduce:active:scale-100",
	],
	{
		variants: {
			variant: {
				default: "border-border-strong bg-surface text-text hover:bg-surface-2",
				primary:
					"border-accent bg-accent text-accent-fg hover:border-accent-hover hover:bg-accent-hover",
				danger:
					"border-danger bg-danger text-[#fff] hover:bg-[color-mix(in_srgb,var(--danger)_88%,#000)] dark:text-[#2a0c0a]",
				ghost:
					"border-transparent bg-transparent text-text-muted hover:bg-surface-2 hover:text-text",
			},
			size: {
				sm: "h-8 rounded-sm px-3 text-[13px] pointer-coarse:before:-inset-y-1.5",
				md: "h-10 rounded-md px-4 text-[14px] pointer-coarse:before:-inset-y-0.5",
				lg: "h-12 rounded-[12px] px-[22px] text-[15px]",
			},
		},
		defaultVariants: { variant: "default", size: "md" },
	},
)

export type ButtonProps = Omit<AriaButtonProps, "className" | "children"> &
	VariantProps<typeof buttonStyles> & {
		icon?: IconName
		trailingIcon?: IconName
		className?: string
		children?: ReactNode
	}

export function Button({
	variant,
	size,
	icon,
	trailingIcon,
	className,
	children,
	...rest
}: ButtonProps): ReactElement {
	return (
		<AriaButton {...rest} className={cn(buttonStyles({ variant, size }), className)}>
			{icon && <Icon name={icon} />}
			{children}
			{trailingIcon && <Icon name={trailingIcon} />}
		</AriaButton>
	)
}

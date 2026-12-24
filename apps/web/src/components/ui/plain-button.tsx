import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode, Ref } from "react"
import { Button as AriaButton, type ButtonProps as AriaButtonProps } from "react-aria-components"

export type PlainButtonProps = Omit<AriaButtonProps, "className" | "children"> & {
	buttonRef?: Ref<HTMLButtonElement>
	className?: string
	children?: ReactNode
}

export function PlainButton({
	buttonRef,
	className,
	children,
	...rest
}: PlainButtonProps): ReactElement {
	return (
		<AriaButton
			{...rest}
			ref={buttonRef}
			className={cn(
				"relative cursor-pointer border-0 bg-transparent p-0 text-left disabled:cursor-default",
				className,
			)}
		>
			{children}
		</AriaButton>
	)
}

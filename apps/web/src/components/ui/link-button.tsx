import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { PlainButton, type PlainButtonProps } from "./plain-button.tsx"

export const linkStyles =
	"font-semibold text-accent underline decoration-accent-line underline-offset-[3px] [transition:text-decoration-color_160ms_ease] hover:decoration-current pointer-coarse:before:absolute pointer-coarse:before:-inset-x-2 pointer-coarse:before:-inset-y-3"

export function LinkButton({ className, ...rest }: PlainButtonProps): ReactElement {
	return (
		<PlainButton
			{...rest}
			className={cn(linkStyles, "disabled:no-underline disabled:opacity-45", className)}
		/>
	)
}

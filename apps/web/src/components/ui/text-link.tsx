import { createLink } from "@tanstack/react-router"
import { cn } from "@web/libs/clsx"
import type { ComponentProps, ReactElement } from "react"
import { linkStyles } from "./link-button.tsx"

function TextAnchor({ className, children, ...rest }: ComponentProps<"a">): ReactElement {
	return (
		<a {...rest} className={cn("relative", linkStyles, className)}>
			{children}
		</a>
	)
}

export const TextLink = createLink(TextAnchor)

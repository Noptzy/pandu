import { createLink } from "@tanstack/react-router"
import { cn } from "@web/libs/clsx"
import type { VariantProps } from "class-variance-authority"
import type { ComponentProps, ReactElement } from "react"
import { buttonStyles } from "./button.tsx"
import { Icon } from "./icon.tsx"
import type { IconName } from "./icon-paths.ts"

type ButtonAnchorProps = ComponentProps<"a"> &
	VariantProps<typeof buttonStyles> & { icon?: IconName }

function ButtonAnchor({
	variant,
	size,
	icon,
	className,
	children,
	...rest
}: ButtonAnchorProps): ReactElement {
	return (
		<a {...rest} className={cn(buttonStyles({ variant, size }), className)}>
			{icon && <Icon name={icon} />}
			{children}
		</a>
	)
}

export const ButtonLink = createLink(ButtonAnchor)

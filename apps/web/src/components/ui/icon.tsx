import { cn } from "@web/libs/clsx"
import { createElement, type ReactElement } from "react"
import { type IconName, iconShapes, shapeKey } from "./icon-paths.ts"

type IconProps = {
	name: IconName
	size?: number
	className?: string
}

export function Icon({ name, size = 16, className }: IconProps): ReactElement {
	return (
		<svg
			data-icon={name}
			viewBox="0 0 24 24"
			width={size}
			height={size}
			fill="none"
			stroke="currentColor"
			strokeWidth={1.6}
			strokeLinecap="round"
			strokeLinejoin="round"
			aria-hidden="true"
			focusable="false"
			className={cn("flex-none", className)}
		>
			{iconShapes[name].map((shape) =>
				createElement(shape.tag, { key: shapeKey(shape), ...shape.attrs }),
			)}
		</svg>
	)
}

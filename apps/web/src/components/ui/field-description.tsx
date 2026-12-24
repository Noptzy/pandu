import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { Text } from "react-aria-components"

type FieldDescriptionProps = {
	children: ReactNode
	live?: boolean
	className?: string
}

export function FieldDescription(props: FieldDescriptionProps): ReactElement {
	return (
		<Text
			slot="description"
			elementType="p"
			aria-live={props.live ? "polite" : undefined}
			className={cn("text-[13px] text-text-faint", props.className)}
		>
			{props.children}
		</Text>
	)
}

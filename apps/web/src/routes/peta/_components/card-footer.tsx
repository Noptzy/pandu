import type { ReactElement, ReactNode } from "react"

type CardFooterProps = {
	children: ReactNode
}

export function CardFooter(props: CardFooterProps): ReactElement {
	return (
		<div className="flex flex-none flex-wrap gap-2 border-t border-border bg-surface px-4 py-3">
			{props.children}
		</div>
	)
}

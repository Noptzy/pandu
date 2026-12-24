import type { ReactElement, ReactNode } from "react"
import { useNearView } from "./use-near-view.ts"

type NearViewProps = {
	className?: string
	children: ReactNode
}

export function NearView(props: NearViewProps): ReactElement {
	const view = useNearView()
	return (
		<div ref={view.targetRef} className={props.className}>
			{view.isNear && props.children}
		</div>
	)
}

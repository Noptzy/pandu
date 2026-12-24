import type { ReactElement } from "react"
import { Bone } from "./bone.tsx"

type CardSkeletonProps = {
	label: string
}

export function CardSkeleton(props: CardSkeletonProps): ReactElement {
	return (
		<div role="status" aria-busy="true" aria-label={props.label} className="grid gap-5 px-5 py-4">
			<Bone className="h-[62px] w-full rounded-[14px]" />
			<div className="grid gap-3">
				<Bone className="h-4 w-2/5 rounded-[4px]" />
				<Bone className="h-3 w-full rounded-[4px]" />
				<Bone className="h-3 w-full rounded-[4px]" />
				<Bone className="h-3 w-4/5 rounded-[4px]" />
			</div>
			<div className="grid gap-3">
				<Bone className="h-4 w-1/3 rounded-[4px]" />
				<Bone className="h-3 w-full rounded-[4px]" />
				<Bone className="h-3 w-3/5 rounded-[4px]" />
			</div>
		</div>
	)
}

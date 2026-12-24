import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

type BoneProps = {
	className: string
}

export function Bone(props: BoneProps): ReactElement {
	return <span aria-hidden="true" className={cn("block bg-surface-3", props.className)} />
}

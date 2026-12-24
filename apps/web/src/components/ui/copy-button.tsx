import type { ReactElement } from "react"
import { IconButton } from "./icon-button.tsx"
import { useCopyButton } from "./use-copy-button.ts"

type CopyButtonProps = {
	text: string
	label: string
	className?: string
}

export function CopyButton(props: CopyButtonProps): ReactElement {
	const view = useCopyButton(props.text)
	return (
		<>
			<IconButton
				icon={view.icon}
				tip={view.tip}
				aria-label={props.label}
				onPress={() => void view.copy()}
				className={props.className}
			/>
			<span role="status" className="sr-only">
				{!view.isIdle && view.tip}
			</span>
		</>
	)
}

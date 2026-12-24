import { StateBox } from "@web/components/ui"
import type { ReactElement } from "react"
import type { LoadFailure } from "../_data/load-failure.ts"

type LoadFailedProps = {
	title: string
	failure: LoadFailure
	onRetry: () => void
	isRetrying: boolean
}

export function LoadFailed(props: LoadFailedProps): ReactElement {
	return (
		<StateBox
			role="alert"
			title={props.title}
			text={props.failure.text}
			helpCode={props.failure.helpCode}
			onRetry={props.onRetry}
			isRetrying={props.isRetrying}
		/>
	)
}

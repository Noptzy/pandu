import type { ReactElement, ReactNode } from "react"
import { Button } from "./button.tsx"

export type StateBoxProps = {
	title: string
	text?: string
	role?: "alert" | "status"
	helpCode?: string | null
	onRetry?: () => void
	isRetrying?: boolean
	children?: ReactNode
}

export function StateBox(props: StateBoxProps): ReactElement {
	return (
		<div
			role={props.role}
			className="mx-auto grid w-[min(420px,100%)] justify-items-start gap-1.5 px-6 py-14 [overflow-wrap:anywhere]"
		>
			<b className="text-[17px] leading-6 font-semibold">{props.title}</b>
			{props.text && <p className="text-text-muted">{props.text}</p>}
			{props.onRetry && (
				<Button
					icon="refresh"
					isPending={props.isRetrying}
					onPress={props.onRetry}
					className="mt-3"
				>
					Coba lagi
				</Button>
			)}
			{props.children && <div className="mt-3 flex flex-wrap gap-2">{props.children}</div>}
			{props.helpCode && (
				<p className="text-[13px] text-text-faint">Kode bantuan {props.helpCode}</p>
			)}
		</div>
	)
}

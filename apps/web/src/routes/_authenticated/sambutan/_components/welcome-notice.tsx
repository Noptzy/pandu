import type { ReactElement } from "react"

export function WelcomeNotice(props: { message: string | null }): ReactElement {
	return (
		<div role="alert" className="grid">
			{props.message && (
				<p className="mt-4 rounded-md bg-danger-soft px-3.5 py-3 text-danger [overflow-wrap:anywhere]">
					{props.message}
				</p>
			)}
		</div>
	)
}

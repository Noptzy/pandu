import type { ReactElement } from "react"

type AnswerErrorProps = {
	id: string
	message: string | undefined
	className?: string
}

export function AnswerError(props: AnswerErrorProps): ReactElement {
	return (
		<div id={props.id} role="alert" className={props.className}>
			{props.message && <p className="text-[13px] text-danger">{props.message}</p>}
		</div>
	)
}

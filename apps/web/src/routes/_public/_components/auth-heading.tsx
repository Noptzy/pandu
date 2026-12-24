import type { ReactElement, ReactNode } from "react"

type AuthHeadingProps = {
	title: string
	subtitle?: ReactNode
	subtitleRole?: "status"
}

export const AUTH_TITLE_CLASS =
	"text-[32px] leading-10 font-semibold tracking-[-.025em] outline-none"

export const AUTH_TEXT_CLASS =
	"mt-2 text-[15px] leading-[23px] text-text-muted [overflow-wrap:anywhere] [&_b]:font-semibold [&_b]:text-text"

export function AuthHeading(props: AuthHeadingProps): ReactElement {
	return (
		<>
			<h1 className={AUTH_TITLE_CLASS}>{props.title}</h1>
			{props.subtitle && (
				<p role={props.subtitleRole} className={AUTH_TEXT_CLASS}>
					{props.subtitle}
				</p>
			)}
		</>
	)
}

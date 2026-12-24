import type { ReactElement, ReactNode } from "react"

export function SwitchLine(props: { children: ReactNode }): ReactElement {
	return <p className="mt-6 text-text-muted">{props.children}</p>
}

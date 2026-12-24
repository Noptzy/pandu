import type { ReactElement, ReactNode } from "react"

export function DialogActions(props: { children: ReactNode }): ReactElement {
	return <div className="mt-1.5 flex flex-wrap justify-end gap-2">{props.children}</div>
}

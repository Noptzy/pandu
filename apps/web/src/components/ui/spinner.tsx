import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

export function Spinner(props: { className?: string }): ReactElement {
	return (
		<span
			aria-hidden="true"
			className={cn(
				"inline-block size-[15px] flex-none animate-[spin_700ms_linear_infinite] rounded-full border-2 border-current border-r-transparent",
				props.className,
			)}
		/>
	)
}

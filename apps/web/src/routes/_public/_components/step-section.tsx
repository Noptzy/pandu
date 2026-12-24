import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"

type StepSectionProps = {
	hidden?: boolean
	backward?: boolean
	labelledBy?: string
	children: ReactNode
}

export function StepSection(props: StepSectionProps): ReactElement {
	return (
		<section
			hidden={props.hidden}
			aria-labelledby={props.labelledBy}
			className={cn(
				"[transition:opacity_240ms_var(--ease-out),translate_240ms_var(--ease-out)] starting:translate-x-4 starting:opacity-0 motion-reduce:starting:translate-x-0",
				props.backward && "starting:-translate-x-4",
			)}
		>
			{props.children}
		</section>
	)
}

import { cn } from "@web/libs/clsx"
import { AUTH_TEXT_CLASS, AUTH_TITLE_CLASS } from "@web/routes/_public/_components/auth-heading.tsx"
import type { ReactElement } from "react"
import type { StepDefinition } from "../_data/step-definition.ts"

export function StepHeading(props: { step: StepDefinition }): ReactElement {
	return (
		<>
			<h1
				id={props.step.headingId}
				tabIndex={-1}
				className={cn(AUTH_TITLE_CLASS, "max-[640px]:text-[26px] max-[640px]:leading-[33px]")}
			>
				{props.step.title}
			</h1>
			<p className={AUTH_TEXT_CLASS}>{props.step.lead}</p>
		</>
	)
}

import { ChoiceGroup } from "@web/components/ui"
import type { ReactElement } from "react"
import { WELCOME_STEPS } from "../_constants/welcome-copy.ts"
import { useTypeStep } from "../_hooks/use-type-step.ts"
import { AnswerError } from "./answer-error.tsx"
import { StepHeading } from "./step-heading.tsx"

const TYPE_STEP = WELCOME_STEPS[1]

export function TypeStep(): ReactElement {
	const view = useTypeStep()
	return (
		<>
			<StepHeading step={TYPE_STEP} />
			<ChoiceGroup
				name="fnbType"
				label={TYPE_STEP.name}
				labelledBy={TYPE_STEP.headingId}
				describedBy={view.describedBy}
				isInvalid={view.isInvalid}
				variant="chip"
				items={view.items}
				value={view.value}
				onChange={view.onChange}
				className="mt-6"
			/>
			<AnswerError id={view.errorId} message={view.error} className="mt-2.5" />
			<p className="mt-3.5 text-[13px] leading-[19px] text-text-muted">{view.note}</p>
		</>
	)
}

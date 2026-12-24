import { ChoiceGroup } from "@web/components/ui"
import type { ReactElement } from "react"
import { STAGE_COPY, WELCOME_STEPS } from "../_constants/welcome-copy.ts"
import { useStageStep } from "../_hooks/use-stage-step.ts"
import { AnswerError } from "./answer-error.tsx"
import { DistrictField } from "./district-field.tsx"
import { StepHeading } from "./step-heading.tsx"

const [STAGE_STEP] = WELCOME_STEPS

export function StageStep(): ReactElement {
	const view = useStageStep()
	return (
		<>
			<StepHeading step={STAGE_STEP} />
			<ChoiceGroup
				name="stage"
				label={STAGE_COPY.groupLabel}
				labelledBy={STAGE_STEP.headingId}
				describedBy={view.describedBy}
				isInvalid={view.isInvalid}
				variant="card"
				items={view.items}
				value={view.value}
				onChange={view.onChange}
				className="mt-6"
			/>
			<AnswerError id={view.errorId} message={view.error} className="mt-2.5" />
			{view.showArea && (
				<div className="[transition:opacity_200ms_var(--ease-out),translate_200ms_var(--ease-out)] starting:-translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0">
					<DistrictField />
				</div>
			)}
		</>
	)
}

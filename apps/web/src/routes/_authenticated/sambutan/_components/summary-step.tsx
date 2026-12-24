import { ReviewList } from "@web/components/ui"
import type { ReactElement } from "react"
import { WELCOME_STEPS } from "../_constants/welcome-copy.ts"
import { useSummaryStep } from "../_hooks/use-summary-step.ts"
import { StepHeading } from "./step-heading.tsx"

const SUMMARY_STEP = WELCOME_STEPS[3]

export function SummaryStep(): ReactElement {
	const view = useSummaryStep()
	return (
		<>
			<StepHeading step={SUMMARY_STEP} />
			<ReviewList rows={view.rows} className="mt-5 border-y border-border" />
			{view.note && <p className="mt-4 text-[15px] leading-[23px] text-text-muted">{view.note}</p>}
		</>
	)
}

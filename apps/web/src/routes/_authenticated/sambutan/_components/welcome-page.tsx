import { SplitLayout } from "@web/components/features/auth"
import { StepForm } from "@web/components/ui/form"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import type { ComponentType, ReactElement } from "react"
import { useWelcomePage } from "../_hooks/use-welcome-page.ts"
import { CustomersStep } from "./customers-step.tsx"
import { StageStep } from "./stage-step.tsx"
import { SummaryStep } from "./summary-step.tsx"
import { TypeStep } from "./type-step.tsx"
import { WelcomeActions } from "./welcome-actions.tsx"
import { WelcomeNotice } from "./welcome-notice.tsx"
import { WelcomePreview } from "./welcome-preview.tsx"
import { WelcomeProgress } from "./welcome-progress.tsx"

const STEP_VIEWS: readonly ComponentType[] = [StageStep, TypeStep, CustomersStep, SummaryStep]

export function WelcomePage(): ReactElement {
	const view = useWelcomePage()
	const Step = STEP_VIEWS[view.step] ?? StageStep
	return (
		<SplitLayout wide aside={<WelcomePreview />}>
			<WelcomeProgress />
			<StepForm onSubmit={view.onSubmit}>
				<div className="min-h-[372px] max-[640px]:min-h-0">
					<StepSection key={view.step} backward={view.wentBack} labelledBy={view.headingId}>
						<Step />
					</StepSection>
				</div>
				<WelcomeNotice message={view.notice} />
				<WelcomeActions />
			</StepForm>
		</SplitLayout>
	)
}

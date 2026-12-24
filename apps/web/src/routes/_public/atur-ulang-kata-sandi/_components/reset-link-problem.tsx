import { ButtonLink } from "@web/components/ui"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import { BACK_TO_LOGIN } from "@web/routes/_public/_constants/auth-copy.ts"
import type { ReactElement } from "react"
import { RESET_COPY, type ResetProblem } from "../_constants/reset-copy.ts"

export function ResetLinkProblem(props: { problem: ResetProblem }): ReactElement {
	return (
		<StepSection>
			<AuthHeading
				title={props.problem.title}
				subtitle={props.problem.text}
				subtitleRole="status"
			/>
			<div className="mt-7 grid gap-[18px]">
				<ButtonLink to="/lupa-kata-sandi" variant="primary" size="lg">
					{RESET_COPY.newLink}
				</ButtonLink>
				<ButtonLink to="/masuk" size="lg">
					{BACK_TO_LOGIN}
				</ButtonLink>
			</div>
		</StepSection>
	)
}

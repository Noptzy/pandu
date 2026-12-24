import { ButtonLink } from "@web/components/ui"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import type { ReactElement } from "react"

export function ResetDoneStep(): ReactElement {
	return (
		<StepSection>
			<AuthHeading
				title="Kata sandi sudah diganti"
				subtitleRole="status"
				subtitle="Semua perangkat yang tadinya masuk sudah dikeluarkan. Masuk lagi pakai kata sandi barumu."
			/>
			<ButtonLink to="/masuk" variant="primary" size="lg" className="mt-7 w-full">
				Masuk
			</ButtonLink>
		</StepSection>
	)
}

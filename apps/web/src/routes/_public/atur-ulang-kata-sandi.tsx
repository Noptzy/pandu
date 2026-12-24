import { createFileRoute } from "@tanstack/react-router"
import type { ReactElement } from "react"
import { RecoveryLayout } from "./_components/recovery-layout.tsx"
import { ResetDoneStep } from "./atur-ulang-kata-sandi/_components/reset-done-step.tsx"
import { ResetFormStep } from "./atur-ulang-kata-sandi/_components/reset-form-step.tsx"
import { ResetLinkProblem } from "./atur-ulang-kata-sandi/_components/reset-link-problem.tsx"
import { captureResetLink } from "./atur-ulang-kata-sandi/_data/reset-link.ts"
import { useResetPage } from "./atur-ulang-kata-sandi/_hooks/use-reset-page.ts"
import { resetPasswordReset } from "./atur-ulang-kata-sandi/_stores/reset-store.ts"

export const Route = createFileRoute("/_public/atur-ulang-kata-sandi")({
	beforeLoad: ({ location }) => captureResetLink(location),
	onLeave: resetPasswordReset,
	component: ResetPasswordPage,
})

function ResetPasswordPage(): ReactElement {
	const view = useResetPage()
	return (
		<RecoveryLayout>
			{view.showForm && <ResetFormStep />}
			{view.problem && <ResetLinkProblem problem={view.problem} />}
			{view.showDone && <ResetDoneStep />}
		</RecoveryLayout>
	)
}

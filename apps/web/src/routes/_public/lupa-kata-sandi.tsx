import { createFileRoute } from "@tanstack/react-router"
import type { ReactElement } from "react"
import { RecoveryLayout } from "./_components/recovery-layout.tsx"
import { ForgotFormStep } from "./lupa-kata-sandi/_components/forgot-form-step.tsx"
import { ForgotSentStep } from "./lupa-kata-sandi/_components/forgot-sent-step.tsx"
import { useForgotPage } from "./lupa-kata-sandi/_hooks/use-forgot-page.ts"
import { resetForgot } from "./lupa-kata-sandi/_stores/forgot-store.ts"

export const Route = createFileRoute("/_public/lupa-kata-sandi")({
	onEnter: resetForgot,
	onLeave: resetForgot,
	component: ForgotPasswordPage,
})

function ForgotPasswordPage(): ReactElement {
	const view = useForgotPage()
	return (
		<RecoveryLayout>
			{!view.sent && <ForgotFormStep />}
			{view.sent && <ForgotSentStep />}
		</RecoveryLayout>
	)
}

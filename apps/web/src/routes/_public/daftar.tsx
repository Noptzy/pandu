import { createFileRoute } from "@tanstack/react-router"
import { REGISTER_ART, ScoreArt, SplitLayout } from "@web/components/features/auth"
import type { ReactElement } from "react"
import { validateRedirectSearch } from "./_schema/redirect-search.ts"
import { AccountStep } from "./daftar/_components/account-step.tsx"
import { BusinessStep } from "./daftar/_components/business-step.tsx"
import { useRegisterForms } from "./daftar/_hooks/use-register-forms.ts"
import { useRegisterPage } from "./daftar/_hooks/use-register-page.ts"
import { resetRegister } from "./daftar/_stores/register-store.ts"

export const Route = createFileRoute("/_public/daftar")({
	validateSearch: validateRedirectSearch,
	onEnter: resetRegister,
	onLeave: resetRegister,
	component: RegisterPage,
})

function RegisterPage(): ReactElement {
	const view = useRegisterPage()
	const forms = useRegisterForms()
	return (
		<SplitLayout brandLinked aside={<ScoreArt copy={REGISTER_ART} />}>
			<p role="status" className="sr-only">
				{view.status}
			</p>
			<AccountStep
				form={forms.accountForm}
				hidden={view.accountHidden}
				wentBack={view.wentBack}
				loginSearch={view.loginSearch}
			/>
			<BusinessStep
				form={forms.businessForm}
				hidden={view.businessHidden}
				submitLabel={view.submitLabel}
				isWaiting={view.isWaiting}
				onBack={view.onBack}
			/>
		</SplitLayout>
	)
}

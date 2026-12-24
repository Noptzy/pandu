import { createFileRoute } from "@tanstack/react-router"
import { LOGIN_ART, ScoreArt, SplitLayout } from "@web/components/features/auth"
import type { ReactElement } from "react"
import { validateRedirectSearch } from "./_schema/redirect-search.ts"
import { LoginStep } from "./masuk/_components/login-step.tsx"
import { loginCooldown } from "./masuk/_stores/login-cooldown.ts"

export const Route = createFileRoute("/_public/masuk")({
	validateSearch: validateRedirectSearch,
	onLeave: () => loginCooldown.clear(),
	component: LoginPage,
})

function LoginPage(): ReactElement {
	return (
		<SplitLayout brandLinked aside={<ScoreArt copy={LOGIN_ART} />}>
			<LoginStep />
		</SplitLayout>
	)
}

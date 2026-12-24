import { createFileRoute } from "@tanstack/react-router"
import { sessionUserId, validateWelcomeSearch } from "@web/libs/auth"
import { WelcomePage } from "./sambutan/_components/welcome-page.tsx"
import { enterWelcome } from "./sambutan/_stores/welcome-store.ts"

export const Route = createFileRoute("/_authenticated/sambutan")({
	validateSearch: validateWelcomeSearch,
	onEnter: (match) => enterWelcome(sessionUserId(match.context.queryClient)),
	component: WelcomePage,
})

import { useSelector } from "@tanstack/react-store"
import { stepDefinition } from "../_data/step-definition.ts"
import { welcomeStore } from "../_stores/welcome-store.ts"
import { useWelcomeActions } from "./use-welcome-actions.ts"

export function useWelcomePage() {
	const actions = useWelcomeActions()
	const step = useSelector(welcomeStore, (state) => state.step)
	const wentBack = useSelector(welcomeStore, (state) => state.wentBack)
	const notice = useSelector(welcomeStore, (state) => state.notice)
	return {
		step,
		headingId: stepDefinition(step).headingId,
		notice,
		wentBack,
		onSubmit: actions.next,
	}
}

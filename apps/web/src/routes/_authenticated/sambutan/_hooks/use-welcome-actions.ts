import { useSelector } from "@tanstack/react-store"
import { clearToasts, pushToast } from "@web/components/ui"
import { WELCOME_ACTIONS } from "../_constants/welcome-copy.ts"
import { WELCOME_STEP } from "../_constants/welcome-values.ts"
import { checkStep } from "../_data/step-validation.ts"
import { answersOf, patchWelcome, welcomeStore } from "../_stores/welcome-store.ts"
import { focusAnswer, focusHeading } from "./focus-targets.ts"
import { useWelcomeSubmit } from "./use-welcome-submit.ts"

function goTo(step: number): void {
	patchWelcome({ step, notice: null, wentBack: step < welcomeStore.get().step })
	focusHeading(step)
}

export function useWelcomeActions() {
	const step = useSelector(welcomeStore, (state) => state.step)
	const { submit, isSubmitting } = useWelcomeSubmit()

	function next(): void {
		const state = welcomeStore.get()
		if (state.submitting) return
		const check = checkStep(state.step, answersOf(state))
		if (!check.ok) {
			patchWelcome({ errors: { ...state.errors, [check.field]: check.message } })
			clearToasts()
			pushToast({ kind: "danger", ...check.toast })
			focusAnswer(check.field)
			return
		}
		if (state.step === WELCOME_STEP.summary) {
			void submit(answersOf(state))
			return
		}
		goTo(state.step + 1)
	}

	function back(): void {
		const current = welcomeStore.get()
		if (current.submitting || current.step === WELCOME_STEP.stage) return
		goTo(current.step - 1)
	}

	return {
		nextLabel: WELCOME_ACTIONS.next[step] ?? WELCOME_ACTIONS.next[0],
		canGoBack: step > WELCOME_STEP.stage,
		isSubmitting,
		next,
		back,
	}
}

import { useNavigate } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import { clearToasts, pushToast } from "@web/components/ui"
import { HOME_PATH, useSaveBusiness, useSession } from "@web/libs/auth"
import { WELCOME_ERRORS } from "../_constants/welcome-copy.ts"
import type { WelcomeAnswers } from "../_constants/welcome-values.ts"
import { incompleteFailure, type SubmitFailure, submitFailure } from "../_data/submit-failure.ts"
import { buildPayload } from "../_schema/welcome-payload.ts"
import { patchWelcome, resetWelcome, welcomeStore } from "../_stores/welcome-store.ts"
import { focusHeading } from "./focus-targets.ts"

function showFailure(failure: SubmitFailure): void {
	patchWelcome({
		submitting: false,
		errors: failure.errors,
		notice: failure.notice,
		...(failure.step === null ? {} : { step: failure.step }),
	})
	if (failure.step === null) return
	clearToasts()
	pushToast({ kind: "danger", ...WELCOME_ERRORS.saved })
	focusHeading(failure.step)
}

export function useWelcomeSubmit() {
	const save = useSaveBusiness()
	const session = useSession()
	const navigate = useNavigate()
	const isSubmitting = useSelector(welcomeStore, (state) => state.submitting)
	const name = session.data?.business.name

	async function submit(answers: WelcomeAnswers): Promise<void> {
		if (welcomeStore.get().submitting) return
		const built = buildPayload(name, answers)
		if (!built.ok) {
			showFailure(incompleteFailure(built.field))
			return
		}
		patchWelcome({ submitting: true, notice: null, errors: {} })
		try {
			await save.mutateAsync(built.payload)
		} catch (error) {
			showFailure(submitFailure(error))
			return
		}
		await navigate({ to: HOME_PATH })
		resetWelcome()
	}

	return { submit, isSubmitting }
}

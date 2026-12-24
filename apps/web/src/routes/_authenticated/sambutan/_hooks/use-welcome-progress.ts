import { useNavigate, useSearch } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import { useSession, WELCOME_RETAKE_SEARCH } from "@web/libs/auth"
import { WELCOME_ACTIONS } from "../_constants/welcome-copy.ts"
import { DEFAULT_ANSWERS, QUESTION_COUNT, WELCOME_STEP } from "../_constants/welcome-values.ts"
import { stepDefinition } from "../_data/step-definition.ts"
import { resetWelcome, welcomeStore } from "../_stores/welcome-store.ts"
import { useWelcomeSubmit } from "./use-welcome-submit.ts"

export function useWelcomeProgress() {
	const step = useSelector(welcomeStore, (state) => state.step)
	const { submit, isSubmitting } = useWelcomeSubmit()
	const session = useSession()
	const navigate = useNavigate()
	const asksRetake = useSearch({
		strict: false,
		select: (search) => search.ulang === WELCOME_RETAKE_SEARCH.ulang,
	})
	const isRetake = asksRetake && session.data?.onboarded === true
	const isFinal = step === WELCOME_STEP.summary
	const name = stepDefinition(step).name
	return {
		label: isFinal ? "Selesai" : `Langkah ${step + 1} dari ${QUESTION_COUNT}`,
		name,
		bars: Array.from({ length: QUESTION_COUNT }, (_unused, index) => ({
			id: `bar-${index + 1}`,
			on: index <= step,
		})),
		status: isFinal
			? "Selesai. Ringkasan jawaban ditampilkan."
			: `Langkah ${step + 1} dari ${QUESTION_COUNT}, ${name}.`,
		canSkip: isRetake || !isFinal,
		skipText: isRetake ? WELCOME_ACTIONS.cancel : WELCOME_ACTIONS.skip,
		skipLabel: isRetake ? WELCOME_ACTIONS.cancelLabel : WELCOME_ACTIONS.skipLabel,
		isSubmitting,
		skip: () => {
			if (isRetake) {
				void navigate({ to: "/app/pengaturan" }).then(resetWelcome)
				return
			}
			void submit(DEFAULT_ANSWERS)
		},
	}
}

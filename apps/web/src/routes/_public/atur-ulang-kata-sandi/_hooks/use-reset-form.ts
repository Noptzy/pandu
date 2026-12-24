import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { waitText } from "@web/libs/api"
import { useResetPassword } from "@web/libs/auth"
import { useCooldown } from "@web/libs/cooldown"
import { RESET_COPY } from "../_constants/reset-copy.ts"
import { resetFeedback } from "../_data/reset-feedback.ts"
import { EMPTY_RESET, RESET_FIELDS, resetSchema } from "../_schema/reset-schema.ts"
import { resetCooldown } from "../_stores/reset-cooldown.ts"
import { finishReset, rejectResetLink, resetStore } from "../_stores/reset-store.ts"

export function useResetForm() {
	const reset = useResetPassword()
	const wait = useCooldown(resetCooldown)
	const form = useAppForm({
		defaultValues: EMPTY_RESET,
		validators: { onChange: resetSchema, onSubmit: resetSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, RESET_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			const { token } = resetStore.get()
			if (token === null || resetCooldown.store.get().remaining > 0) return
			try {
				await reset.mutateAsync({ token, password: value.password })
			} catch (error) {
				const feedback = resetFeedback(error)
				if (resetStore.get().token !== token) return
				if (feedback.rejected) {
					rejectResetLink()
					return
				}
				if (feedback.retryAfter !== null) resetCooldown.start(feedback.retryAfter)
				applyServerFeedback(formApi, feedback.form, RESET_FIELDS)
				return
			} finally {
				reset.reset()
			}
			if (resetStore.get().token === token) finishReset()
		},
	})
	return {
		form,
		submitLabel: wait.active ? `Coba lagi dalam ${waitText(wait.remaining)}` : RESET_COPY.submit,
		isWaiting: wait.active,
	}
}

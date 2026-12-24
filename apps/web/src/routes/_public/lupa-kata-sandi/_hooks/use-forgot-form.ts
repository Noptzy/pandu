import { useSelector } from "@tanstack/react-store"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { waitText } from "@web/libs/api"
import { authFeedback, useForgotPassword } from "@web/libs/auth"
import { useCooldown } from "@web/libs/cooldown"
import { FORGOT_FIELDS, forgotSchema } from "../_schema/forgot-schema.ts"
import { forgotCooldown } from "../_stores/forgot-cooldown.ts"
import { forgotStore, markSent } from "../_stores/forgot-store.ts"

export function useForgotForm() {
	const savedEmail = useSelector(forgotStore, (state) => state.email)
	const forgot = useForgotPassword()
	const wait = useCooldown(forgotCooldown)
	const form = useAppForm({
		defaultValues: { email: savedEmail },
		validators: { onChange: forgotSchema, onSubmit: forgotSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, FORGOT_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			if (forgotCooldown.store.get().remaining > 0) return
			const email = value.email.trim()
			try {
				await forgot.mutateAsync({ email })
			} catch (error) {
				const { fields, message, retryAfter } = authFeedback(error)
				if (retryAfter !== null) forgotCooldown.start(retryAfter)
				applyServerFeedback(formApi, { fields, message }, FORGOT_FIELDS)
				return
			}
			markSent(email)
		},
	})
	return {
		form,
		submitLabel: wait.active ? `Coba lagi dalam ${waitText(wait.remaining)}` : "Kirim tautan",
		isWaiting: wait.active,
	}
}

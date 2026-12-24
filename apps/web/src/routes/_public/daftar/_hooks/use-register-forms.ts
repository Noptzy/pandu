import { useRouter } from "@tanstack/react-router"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { authFeedback, useRegister } from "@web/libs/auth"
import { focusFieldSoon } from "../_data/focus-field-soon.ts"
import { splitRegisterFeedback } from "../_data/register-feedback.ts"
import {
	ACCOUNT_FIELDS,
	accountSchema,
	BUSINESS_FIELDS,
	businessSchema,
	EMPTY_ACCOUNT,
	EMPTY_BUSINESS,
	toRegisterPayload,
} from "../_schema/register-schema.ts"
import { registerCooldown } from "../_stores/register-cooldown.ts"
import { goToAccount, goToBusiness } from "../_stores/register-store.ts"

export function useRegisterForms() {
	const router = useRouter()
	const register = useRegister()
	const accountForm = useAppForm({
		defaultValues: EMPTY_ACCOUNT,
		validators: { onChange: accountSchema, onSubmit: accountSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, ACCOUNT_FIELDS),
		onSubmit: () => {
			goToBusiness()
			focusFieldSoon("businessName")
		},
	})
	const businessForm = useAppForm({
		defaultValues: EMPTY_BUSINESS,
		validators: { onChange: businessSchema, onSubmit: businessSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, BUSINESS_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			if (registerCooldown.store.get().remaining > 0) return
			const session = await register
				.mutateAsync(toRegisterPayload(accountForm.state.values, value))
				.catch((error: unknown) => {
					const retryAfter = authFeedback(error).retryAfter
					if (retryAfter !== null) registerCooldown.start(retryAfter)
					const feedback = splitRegisterFeedback(error)
					if (feedback.firstAccountField) {
						applyServerFeedback(accountForm, feedback.account, ACCOUNT_FIELDS)
						goToAccount()
						focusFieldSoon(feedback.firstAccountField)
						return null
					}
					applyServerFeedback(formApi, feedback.business, BUSINESS_FIELDS)
					return null
				})
				.finally(() => register.reset())
			if (session) await router.navigate({ to: "/sambutan" })
		},
	})
	return { accountForm, businessForm }
}

export type RegisterForms = ReturnType<typeof useRegisterForms>

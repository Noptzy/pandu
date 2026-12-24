import { useStore } from "@tanstack/react-form"
import { pushToast } from "@web/components/ui"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import type { BusinessProfile } from "@web/libs/api"
import { useKeepDraft, useRestoredDraft, useSaveBusiness } from "@web/libs/auth"
import { SAVE_COPY } from "../_constants/settings-copy.ts"
import { toBusinessPayload } from "../_data/business-payload.ts"
import { saveFailure } from "../_data/settings-failure.ts"
import { PROFILE_FIELDS, profileSchema } from "../_schema/settings-schema.ts"

export function useProfileForm(business: BusinessProfile) {
	const save = useSaveBusiness()
	const draft = useRestoredDraft<{ name: string }>("profile")
	const form = useAppForm({
		defaultValues: draft ?? { name: business.name },
		validators: { onChange: profileSchema, onSubmit: profileSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, PROFILE_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			const payload = toBusinessPayload(business, value.name)
			if (!payload) {
				pushToast({ kind: "danger", title: SAVE_COPY.failed, text: SAVE_COPY.incomplete })
				return
			}
			if (payload.name === business.name) return
			try {
				const saved = await save.mutateAsync(payload)
				formApi.reset({ name: saved.name })
				pushToast({ kind: "success", title: SAVE_COPY.saved })
			} catch (error) {
				const { nameError, toast } = saveFailure(error)
				if (nameError) {
					const feedback = { fields: { name: nameError }, message: null }
					applyServerFeedback(formApi, feedback, PROFILE_FIELDS)
				}
				if (toast) pushToast({ kind: "danger", title: SAVE_COPY.failed, text: toast })
			}
		},
	})
	useKeepDraft("profile", () => form.state.values)
	const isUnchanged = useStore(form.store, (state) => state.values.name.trim() === business.name)
	return { form, isUnchanged }
}

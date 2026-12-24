import { useStore } from "@tanstack/react-form"
import { useNavigate } from "@tanstack/react-router"
import { applyServerFeedback, useAppForm } from "@web/components/ui/form"
import { LOGIN_PATH, useDeleteBusiness } from "@web/libs/auth"
import { confirmLabel } from "../_constants/settings-copy.ts"
import { deleteFeedback } from "../_data/settings-failure.ts"
import {
	DELETE_FIELDS,
	deleteSchema,
	EMPTY_DELETE,
	matchesBusinessName,
} from "../_schema/settings-schema.ts"
import { closeDeleteDialog } from "../_stores/delete-dialog-store.ts"

export function useDeleteForm(businessName: string) {
	const remove = useDeleteBusiness()
	const navigate = useNavigate()
	const form = useAppForm({
		defaultValues: EMPTY_DELETE,
		validators: { onChange: deleteSchema, onSubmit: deleteSchema },
		onSubmit: async ({ value, formApi }) => {
			if (!matchesBusinessName(value.confirmName, businessName)) return
			try {
				await remove.mutateAsync({ confirmName: value.confirmName.trim() })
			} catch (error) {
				applyServerFeedback(formApi, deleteFeedback(error), DELETE_FIELDS)
				return
			}
			closeDeleteDialog()
			await navigate({ to: LOGIN_PATH })
		},
	})
	const matches = useStore(form.store, (state) =>
		matchesBusinessName(state.values.confirmName, businessName),
	)
	const isDeleting = useStore(form.store, (state) => state.isSubmitting)
	return { form, matches, isDeleting, label: confirmLabel(businessName), cancel: closeDeleteDialog }
}

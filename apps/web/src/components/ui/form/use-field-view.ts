import { useStore } from "@tanstack/react-form"
import { fieldErrorMessage } from "./field-error.ts"
import { useFieldContext, useFormContext } from "./form-context.ts"

type FieldView = {
	error: string | undefined
	onBlur: () => void
}

export function useFieldView<TValue = string>(): FieldView {
	const field = useFieldContext<TValue>()
	const form = useFormContext()
	const attempted = useStore(form.store, (state) => state.submissionAttempts > 0)
	const { isBlurred, errors } = field.state.meta
	return {
		error: isBlurred || attempted ? fieldErrorMessage(errors) : undefined,
		onBlur: () => {
			field.handleBlur()
			void field.validate("change")
		},
	}
}

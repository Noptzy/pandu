import { useFieldContext, useFieldView } from "@web/components/ui/form"
import type { SyntheticEvent } from "react"

export function useAgreeField() {
	const field = useFieldContext<boolean>()
	const view = useFieldView<boolean>()
	const errorId = `${field.name}-error`
	return {
		name: field.name,
		checked: field.state.value,
		onChange: field.handleChange,
		onBlur: view.onBlur,
		error: view.error,
		isInvalid: Boolean(view.error),
		errorId,
		describedBy: view.error ? errorId : undefined,
		keepUnchanged: (event: SyntheticEvent) => event.stopPropagation(),
	}
}

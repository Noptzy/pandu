import type { ReactElement } from "react"
import { PasswordInput, type PasswordInputProps } from "../password-input.tsx"
import { useFieldContext, useFormContext } from "./form-context.ts"
import { useFieldView } from "./use-field-view.ts"

type FieldPasswordProps = Omit<
	PasswordInputProps,
	"name" | "value" | "onChange" | "onBlur" | "error" | "forceMask"
>

export function FieldPassword(props: FieldPasswordProps): ReactElement {
	const field = useFieldContext<string>()
	const view = useFieldView()
	const form = useFormContext()
	return (
		<form.Subscribe selector={(state) => state.isSubmitting}>
			{(isSubmitting) => (
				<PasswordInput
					{...props}
					name={field.name}
					value={field.state.value}
					onChange={field.handleChange}
					onBlur={view.onBlur}
					error={view.error}
					forceMask={isSubmitting}
				/>
			)}
		</form.Subscribe>
	)
}

import type { ReactElement } from "react"
import { Input, type InputProps } from "../input.tsx"
import { useFieldContext } from "./form-context.ts"
import { useFieldView } from "./use-field-view.ts"

type FieldInputProps = Omit<InputProps, "name" | "value" | "onChange" | "onBlur" | "error">

export function FieldInput(props: FieldInputProps): ReactElement {
	const field = useFieldContext<string>()
	const view = useFieldView()
	return (
		<Input
			{...props}
			name={field.name}
			value={field.state.value}
			onChange={field.handleChange}
			onBlur={view.onBlur}
			error={view.error}
		/>
	)
}

import type { ReactElement, ReactNode } from "react"
import { Form } from "react-aria-components"
import { useFormContext } from "./form-context.ts"

export function FormRoot(props: { children: ReactNode; className?: string }): ReactElement {
	const form = useFormContext()
	return (
		<Form
			validationBehavior="aria"
			className={props.className}
			onSubmit={(event) => {
				event.preventDefault()
				if (form.state.isSubmitting) return
				void form.handleSubmit()
			}}
		>
			{props.children}
		</Form>
	)
}

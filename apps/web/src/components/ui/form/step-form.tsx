import type { ReactElement, ReactNode } from "react"
import { Form } from "react-aria-components"

type StepFormProps = {
	onSubmit: () => void
	children: ReactNode
	className?: string
}

export function StepForm(props: StepFormProps): ReactElement {
	return (
		<Form
			validationBehavior="aria"
			className={props.className}
			onSubmit={(event) => {
				event.preventDefault()
				props.onSubmit()
			}}
		>
			{props.children}
		</Form>
	)
}

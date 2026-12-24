import type { ReactElement, ReactNode } from "react"
import { Button } from "../button.tsx"
import { Spinner } from "../spinner.tsx"
import { useFormContext } from "./form-context.ts"

type SubmitButtonProps = {
	children: ReactNode
	className?: string
	isDisabled?: boolean
	variant?: "primary" | "danger"
}

export function SubmitButton(props: SubmitButtonProps): ReactElement {
	const form = useFormContext()
	return (
		<form.Subscribe selector={(state) => state.isSubmitting}>
			{(isSubmitting) => (
				<Button
					type="submit"
					variant={props.variant ?? "primary"}
					isPending={isSubmitting}
					isDisabled={props.isDisabled}
					className={props.className}
				>
					{props.children}
					{isSubmitting && <Spinner />}
				</Button>
			)}
		</form.Subscribe>
	)
}

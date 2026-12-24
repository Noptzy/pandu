import type { ReactElement } from "react"
import { fieldErrorMessage } from "./field-error.ts"
import { useFormContext } from "./form-context.ts"

export function FormError(): ReactElement {
	const form = useFormContext()
	return (
		<form.Subscribe selector={(state) => fieldErrorMessage([state.errorMap.onSubmit])}>
			{(message) => (
				<div role="alert" className="grid empty:hidden">
					{message && (
						<p className="rounded-md bg-danger-soft px-3.5 py-3 text-[14px] text-danger [overflow-wrap:anywhere]">
							{message}
						</p>
					)}
				</div>
			)}
		</form.Subscribe>
	)
}

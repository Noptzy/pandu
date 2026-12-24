import type { ReactElement } from "react"
import { z } from "zod"
import { useAppForm } from "../app-form.ts"
import { applyServerFeedback, reportInvalidFields } from "../form-feedback.ts"

const ORDER = ["email", "password"]

const schema = z.object({
	email: z.string().trim().min(1, "Tulis emailmu dulu."),
	password: z.string().min(12, "Kata sandi minimal 12 karakter."),
})

type HarnessProps = {
	onSubmit: (value: { email: string; password: string }) => Promise<void> | void
	holdSubmit?: boolean
	submitVariant?: "danger"
	serverFeedback?: { fields: Record<string, string>; message: string | null }
}

export function FormHarness(props: HarnessProps): ReactElement {
	const form = useAppForm({
		defaultValues: { email: "", password: "" },
		validators: { onChange: schema, onSubmit: schema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, ORDER),
		onSubmit: async ({ value, formApi }) => {
			await props.onSubmit(value)
			if (props.serverFeedback) applyServerFeedback(formApi, props.serverFeedback, ORDER)
		},
	})
	return (
		<form.AppForm>
			<form.FormRoot>
				<form.AppField name="email">
					{(field) => <field.FieldInput label="Email" autoComplete="email" />}
				</form.AppField>
				<form.AppField name="password">
					{(field) => <field.FieldPassword label="Kata sandi" autoComplete="new-password" />}
				</form.AppField>
				<form.FormError />
				<form.SubmitButton variant={props.submitVariant} isDisabled={props.holdSubmit}>
					Kirim
				</form.SubmitButton>
			</form.FormRoot>
		</form.AppForm>
	)
}

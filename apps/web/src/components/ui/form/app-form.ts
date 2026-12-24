import { createFormHook } from "@tanstack/react-form"
import { FieldInput } from "./field-input.tsx"
import { FieldPassword } from "./field-password.tsx"
import { fieldContext, formContext } from "./form-context.ts"
import { FormError } from "./form-error.tsx"
import { FormRoot } from "./form-root.tsx"
import { SubmitButton } from "./submit-button.tsx"

export const { useAppForm, withForm } = createFormHook({
	fieldContext,
	formContext,
	fieldComponents: { FieldInput, FieldPassword },
	formComponents: { SubmitButton, FormRoot, FormError },
})

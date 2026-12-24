import { Button } from "@web/components/ui"
import {
	FORM_GRID_CLASS,
	SUBMIT_BUTTON_CLASS,
} from "@web/routes/_public/_components/auth-classes.ts"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import type { ReactElement } from "react"
import { BUSINESS_COPY } from "../_constants/register-copy.ts"
import type { RegisterForms } from "../_hooks/use-register-forms.ts"
import { AgreeCheckbox } from "./agree-checkbox.tsx"

type BusinessStepProps = {
	form: RegisterForms["businessForm"]
	hidden: boolean
	submitLabel: string
	isWaiting: boolean
	onBack: () => void
}

export function BusinessStep(props: BusinessStepProps): ReactElement {
	const form = props.form
	return (
		<StepSection hidden={props.hidden}>
			<AuthHeading title={BUSINESS_COPY.title} subtitle={BUSINESS_COPY.text} />
			<form.AppForm>
				<form.FormRoot className={FORM_GRID_CLASS}>
					<form.AppField name="businessName">
						{(field) => <field.FieldInput label="Nama usaha" placeholder="Kopi Senja" />}
					</form.AppField>
					<form.AppField name="agreed">{() => <AgreeCheckbox />}</form.AppField>
					<form.FormError />
					<div className="mt-1.5 grid grid-cols-[auto_minmax(0,1fr)] gap-2">
						<Button size="lg" onPress={props.onBack}>
							Kembali
						</Button>
						<form.SubmitButton className={SUBMIT_BUTTON_CLASS} isDisabled={props.isWaiting}>
							{props.submitLabel}
						</form.SubmitButton>
					</div>
				</form.FormRoot>
			</form.AppForm>
		</StepSection>
	)
}

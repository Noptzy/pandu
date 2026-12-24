import {
	FORM_GRID_CLASS,
	SUBMIT_BUTTON_CLASS,
} from "@web/routes/_public/_components/auth-classes.ts"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { PasswordMeter } from "@web/routes/_public/_components/password-meter.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import type { ReactElement } from "react"
import { RESET_COPY } from "../_constants/reset-copy.ts"
import { useResetForm } from "../_hooks/use-reset-form.ts"

export function ResetFormStep(): ReactElement {
	const view = useResetForm()
	return (
		<StepSection>
			<AuthHeading title={RESET_COPY.title} subtitle={RESET_COPY.text} />
			<view.form.AppForm>
				<view.form.FormRoot className={FORM_GRID_CLASS}>
					<view.form.FormError />
					<view.form.AppField name="password">
						{(field) => (
							<field.FieldPassword label="Kata sandi baru" autoComplete="new-password">
								<PasswordMeter />
							</field.FieldPassword>
						)}
					</view.form.AppField>
					<view.form.SubmitButton className={SUBMIT_BUTTON_CLASS} isDisabled={view.isWaiting}>
						{view.submitLabel}
					</view.form.SubmitButton>
				</view.form.FormRoot>
			</view.form.AppForm>
		</StepSection>
	)
}

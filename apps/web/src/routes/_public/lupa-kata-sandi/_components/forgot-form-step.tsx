import {
	FORM_GRID_CLASS,
	SUBMIT_BUTTON_CLASS,
} from "@web/routes/_public/_components/auth-classes.ts"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { BackToLogin } from "@web/routes/_public/_components/back-to-login.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import type { ReactElement } from "react"
import { useForgotForm } from "../_hooks/use-forgot-form.ts"

export function ForgotFormStep(): ReactElement {
	const view = useForgotForm()
	return (
		<StepSection>
			<AuthHeading
				title="Lupa kata sandi"
				subtitle="Tulis email akunmu. Kami kirim tautan untuk membuat kata sandi baru."
			/>
			<view.form.AppForm>
				<view.form.FormRoot className={FORM_GRID_CLASS}>
					<view.form.FormError />
					<view.form.AppField name="email">
						{(field) => (
							<field.FieldInput
								label="Email"
								type="email"
								autoComplete="email"
								placeholder="nama@usahamu.id"
							/>
						)}
					</view.form.AppField>
					<view.form.SubmitButton className={SUBMIT_BUTTON_CLASS} isDisabled={view.isWaiting}>
						{view.submitLabel}
					</view.form.SubmitButton>
				</view.form.FormRoot>
			</view.form.AppForm>
			<BackToLogin />
		</StepSection>
	)
}

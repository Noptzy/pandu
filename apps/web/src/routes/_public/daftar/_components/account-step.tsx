import { TextLink } from "@web/components/ui"
import {
	FORM_GRID_CLASS,
	SUBMIT_BUTTON_CLASS,
} from "@web/routes/_public/_components/auth-classes.ts"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { PasswordMeter } from "@web/routes/_public/_components/password-meter.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import { SwitchLine } from "@web/routes/_public/_components/switch-line.tsx"
import type { ReactElement } from "react"
import { ACCOUNT_COPY } from "../_constants/register-copy.ts"
import type { RegisterForms } from "../_hooks/use-register-forms.ts"

type AccountStepProps = {
	form: RegisterForms["accountForm"]
	hidden: boolean
	wentBack: boolean
	loginSearch: { redirect?: string }
}

export function AccountStep(props: AccountStepProps): ReactElement {
	const form = props.form
	return (
		<StepSection hidden={props.hidden} backward={props.wentBack}>
			<AuthHeading title={ACCOUNT_COPY.title} subtitle={ACCOUNT_COPY.text} />
			<form.AppForm>
				<form.FormRoot className={FORM_GRID_CLASS}>
					<form.AppField name="name">
						{(field) => (
							<field.FieldInput label="Nama kamu" autoComplete="name" placeholder="Rani Lestari" />
						)}
					</form.AppField>
					<form.AppField name="email">
						{(field) => (
							<field.FieldInput
								label="Email"
								type="email"
								autoComplete="email"
								placeholder="nama@usahamu.id"
							/>
						)}
					</form.AppField>
					<form.AppField name="password">
						{(field) => (
							<field.FieldPassword label="Kata sandi" autoComplete="new-password">
								<PasswordMeter />
							</field.FieldPassword>
						)}
					</form.AppField>
					<form.SubmitButton className={SUBMIT_BUTTON_CLASS}>Lanjut</form.SubmitButton>
				</form.FormRoot>
			</form.AppForm>
			<SwitchLine>
				Sudah punya akun?{" "}
				<TextLink to="/masuk" search={props.loginSearch}>
					Masuk
				</TextLink>
			</SwitchLine>
		</StepSection>
	)
}

import { TextLink } from "@web/components/ui"
import {
	FORM_GRID_CLASS,
	SUBMIT_BUTTON_CLASS,
} from "@web/routes/_public/_components/auth-classes.ts"
import { AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import { SwitchLine } from "@web/routes/_public/_components/switch-line.tsx"
import type { ReactElement } from "react"
import { useLoginForm } from "../_hooks/use-login-form.ts"

export function LoginStep(): ReactElement {
	const view = useLoginForm()
	return (
		<StepSection>
			<AuthHeading title="Masuk ke PANDU" subtitle="Lanjutkan cek lokasi dan rencana produksimu." />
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
					<view.form.AppField name="password">
						{(field) => (
							<field.FieldPassword
								label="Kata sandi"
								autoComplete="current-password"
								labelAction={<TextLink to="/lupa-kata-sandi">Lupa kata sandi?</TextLink>}
							/>
						)}
					</view.form.AppField>
					<view.form.SubmitButton className={SUBMIT_BUTTON_CLASS} isDisabled={view.isWaiting}>
						{view.submitLabel}
					</view.form.SubmitButton>
				</view.form.FormRoot>
			</view.form.AppForm>
			<SwitchLine>
				Belum punya akun?{" "}
				<TextLink to="/daftar" search={view.registerSearch}>
					Daftar gratis
				</TextLink>
			</SwitchLine>
		</StepSection>
	)
}

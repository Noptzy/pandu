import { Button, ButtonLink } from "@web/components/ui"
import { AUTH_TEXT_CLASS, AuthHeading } from "@web/routes/_public/_components/auth-heading.tsx"
import { StepSection } from "@web/routes/_public/_components/step-section.tsx"
import { BACK_TO_LOGIN } from "@web/routes/_public/_constants/auth-copy.ts"
import type { ReactElement } from "react"
import { useForgotPage } from "../_hooks/use-forgot-page.ts"

export function ForgotSentStep(): ReactElement {
	const view = useForgotPage()
	return (
		<StepSection>
			<AuthHeading
				title="Cek emailmu"
				subtitleRole="status"
				subtitle={
					<>
						Kalau <b>{view.email}</b> terdaftar di PANDU, kami kirim tautan untuk membuat kata sandi
						baru ke sana.
					</>
				}
			/>
			<p className={AUTH_TEXT_CLASS}>
				Tautannya berlaku 30 menit dan hanya bisa dipakai sekali. Kalau belum ada dalam beberapa
				menit, lihat folder spam.
			</p>
			<div className="mt-7 grid gap-[18px]">
				<ButtonLink to="/masuk" variant="primary" size="lg">
					{BACK_TO_LOGIN}
				</ButtonLink>
				<Button size="lg" onPress={view.editEmail}>
					Kirim ulang atau ganti email
				</Button>
			</div>
		</StepSection>
	)
}

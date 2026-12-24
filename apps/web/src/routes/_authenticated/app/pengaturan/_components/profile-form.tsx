import type { BusinessProfile } from "@web/libs/api"
import type { ReactElement } from "react"
import { NAME_COPY } from "../_constants/settings-copy.ts"
import { useProfileForm } from "../_hooks/use-profile-form.ts"

export function ProfileForm(props: { business: BusinessProfile }): ReactElement {
	const view = useProfileForm(props.business)
	return (
		<view.form.AppForm>
			<view.form.FormRoot className="grid w-full max-w-[420px] justify-items-start gap-[18px]">
				<view.form.AppField name="name">
					{(field) => (
						<field.FieldInput
							label={NAME_COPY.title}
							hideLabel
							autoComplete="organization"
							className="w-full"
						/>
					)}
				</view.form.AppField>
				<view.form.SubmitButton isDisabled={view.isUnchanged}>
					{NAME_COPY.save}
				</view.form.SubmitButton>
			</view.form.FormRoot>
		</view.form.AppForm>
	)
}

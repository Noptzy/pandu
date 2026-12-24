import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { DELETE_COPY } from "../_constants/settings-copy.ts"
import { useDeleteForm } from "../_hooks/use-delete-form.ts"

export function DeleteForm(props: { businessName: string }): ReactElement {
	const view = useDeleteForm(props.businessName)
	return (
		<view.form.AppForm>
			<view.form.FormRoot className="grid gap-4">
				<p className="rounded-md bg-danger-soft px-3.5 py-3 text-[14px] text-danger">
					{DELETE_COPY.warning}
				</p>
				<view.form.AppField name="confirmName">
					{(field) => <field.FieldInput label={view.label} autoComplete="off" autoFocus />}
				</view.form.AppField>
				<view.form.FormError />
				<div className="mt-1.5 flex justify-end gap-2">
					<Button isDisabled={view.isDeleting} onPress={view.cancel}>
						{DELETE_COPY.cancel}
					</Button>
					<view.form.SubmitButton variant="danger" isDisabled={!view.matches}>
						{DELETE_COPY.action}
					</view.form.SubmitButton>
				</div>
			</view.form.FormRoot>
		</view.form.AppForm>
	)
}

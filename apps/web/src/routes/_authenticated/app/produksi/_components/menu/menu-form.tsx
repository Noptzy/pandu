import { Button, Dialog, Icon, ReviewList, Spinner } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import {
	type MenuFormModel,
	useMenuForm,
} from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-form.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"
import { MenuFormFields } from "./menu-form-fields.tsx"

function Review(props: { view: MenuFormModel; onClose: () => void }): ReactElement {
	const { view } = props
	return (
		<>
			<ReviewList rows={view.rows} />
			<DialogActions>
				<Button variant="ghost" isDisabled={view.isSaving} onPress={view.back} className="mr-auto">
					Kembali
				</Button>
				<Button isDisabled={view.isSaving} onPress={props.onClose}>
					Batal
				</Button>
				<Button variant="primary" isPending={view.isSaving} onPress={view.confirm}>
					Simpan menu
					{view.isSaving && <Spinner />}
				</Button>
			</DialogActions>
		</>
	)
}

type MenuFormProps = {
	item: MenuItem | null
	onClose: () => void
	onDelete: (item: MenuItem) => void
}

export function MenuForm(props: MenuFormProps): ReactElement {
	const { item } = props
	const view = useMenuForm(item, props.onClose)
	return (
		<Dialog
			isOpen
			onOpenChange={(isOpen) => {
				if (!isOpen && !view.isSaving) props.onClose()
			}}
			title={view.title}
			description={view.stepText}
			closeIcon={<Icon name="x" />}
		>
			<view.form.AppForm>
				{view.isReview && <Review view={view} onClose={props.onClose} />}
				{!view.isReview && (
					<view.form.FormRoot className="grid gap-4">
						<MenuFormFields form={view.form} />
						<view.form.FormError />
						<DialogActions>
							{item && (
								<Button
									variant="ghost"
									onPress={() => props.onDelete(item)}
									className="mr-auto text-danger hover:text-danger"
								>
									Hapus menu
								</Button>
							)}
							<Button onPress={props.onClose}>Batal</Button>
							<view.form.SubmitButton isDisabled={view.isUnchanged}>Periksa</view.form.SubmitButton>
						</DialogActions>
					</view.form.FormRoot>
				)}
			</view.form.AppForm>
		</Dialog>
	)
}

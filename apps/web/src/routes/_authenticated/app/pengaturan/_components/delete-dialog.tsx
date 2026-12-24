import { Dialog, Icon } from "@web/components/ui"
import type { ReactElement } from "react"
import { DELETE_COPY } from "../_constants/settings-copy.ts"
import { useDeleteDialog } from "../_hooks/use-delete-dialog.ts"
import { DeleteForm } from "./delete-form.tsx"

export function DeleteDialog(): ReactElement {
	const view = useDeleteDialog()
	return (
		<Dialog
			isOpen={view.isOpen}
			onOpenChange={view.setOpen}
			title={view.title}
			description={DELETE_COPY.dialogDescription}
			closeIcon={<Icon name="x" />}
		>
			<DeleteForm businessName={view.businessName} />
		</Dialog>
	)
}

import { Button, Dialog, Icon } from "@web/components/ui"
import type { ReactElement } from "react"
import { WATCHLIST_COPY } from "../_constants/dashboard-copy.ts"
import { useRemoveDialog } from "../_hooks/use-remove-dialog.ts"

export function RemoveDialog(): ReactElement {
	const view = useRemoveDialog()

	return (
		<Dialog
			isOpen={view.isOpen}
			onOpenChange={view.onOpenChange}
			title={view.title}
			description={WATCHLIST_COPY.dialogDescription}
			closeIcon={<Icon name="x" />}
			footer={
				<>
					<Button autoFocus onPress={view.cancel}>
						{WATCHLIST_COPY.cancel}
					</Button>
					<Button variant="danger" icon="trash" isPending={view.isPending} onPress={view.confirm}>
						{WATCHLIST_COPY.confirm}
					</Button>
				</>
			}
		>
			<p className="rounded-md bg-danger-soft px-3.5 py-3 text-[14px] text-danger">
				{WATCHLIST_COPY.dialogWarning}
			</p>
		</Dialog>
	)
}

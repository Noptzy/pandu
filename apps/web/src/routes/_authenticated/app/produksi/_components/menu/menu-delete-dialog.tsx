import { Button, Dialog, Icon, Spinner } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import { useMenuDelete } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-delete.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"

export function MenuDeleteDialog(props: { item: MenuItem; onClose: () => void }): ReactElement {
	const view = useMenuDelete(props.item, props.onClose)
	return (
		<Dialog isOpen onOpenChange={view.changeOpen} title={view.title} closeIcon={<Icon name="x" />}>
			<p className="text-[14px] text-text-muted [overflow-wrap:anywhere]">{view.warning}</p>
			<DialogActions>
				<Button isDisabled={view.isDeleting} onPress={props.onClose}>
					Batal
				</Button>
				<Button variant="danger" isPending={view.isDeleting} onPress={view.confirm}>
					Hapus menu
					{view.isDeleting && <Spinner />}
				</Button>
			</DialogActions>
		</Dialog>
	)
}

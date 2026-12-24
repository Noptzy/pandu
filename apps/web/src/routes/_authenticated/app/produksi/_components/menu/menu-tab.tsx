import { Card } from "@web/components/ui"
import { useMenuFilters } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-filters.ts"
import { useMenuList } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-list.ts"
import type { ProductionPageModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-production-page.ts"
import type { ReactElement } from "react"
import { MenuContent } from "./menu-content.tsx"
import { MenuDeleteDialog } from "./menu-delete-dialog.tsx"
import { MenuForm } from "./menu-form.tsx"
import { MenuToolbar } from "./menu-toolbar.tsx"

export function MenuTab(props: { page: Pick<ProductionPageModel, "menu"> }): ReactElement {
	const filters = useMenuFilters()
	const list = useMenuList()
	const dialogs = props.page.menu
	return (
		<>
			<Card className="min-w-0 overflow-hidden">
				<MenuToolbar filters={filters} />
				<MenuContent list={list} dialogs={dialogs} onClear={filters.clear} />
			</Card>
			{dialogs.dialog?.kind === "form" && (
				<MenuForm item={dialogs.dialog.item} onClose={dialogs.close} onDelete={dialogs.remove} />
			)}
			{dialogs.dialog?.kind === "delete" && (
				<MenuDeleteDialog item={dialogs.dialog.item} onClose={dialogs.close} />
			)}
		</>
	)
}

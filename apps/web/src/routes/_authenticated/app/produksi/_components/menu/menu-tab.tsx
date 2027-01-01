import { Card, pushToast } from "@web/components/ui"
import { type MenuItem, useSaveMenu } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import { useMenuFilters } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-filters.ts"
import { useMenuList } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-list.ts"
import type { ProductionPageModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-production-page.ts"
import { menuFormValues, toMenuPayload } from "@web/routes/_authenticated/app/produksi/_schema/menu.ts"
import { type ReactElement, useState } from "react"
import { MenuContent } from "./menu-content.tsx"
import { MenuDeleteDialog } from "./menu-delete-dialog.tsx"
import { MenuForm } from "./menu-form.tsx"
import { MenuToolbar } from "./menu-toolbar.tsx"

export function MenuTab(props: { page: Pick<ProductionPageModel, "menu"> }): ReactElement {
	const filters = useMenuFilters()
	const list = useMenuList()
	const dialogs = props.page.menu
	const save = useSaveMenu()
	const [adjustingId, setAdjustingId] = useState<string | null>(null)

	const adjustStock = async (item: MenuItem, delta: number) => {
		const nextStock = Math.max(0, item.stock + delta)
		if (nextStock === item.stock || save.isPending) return
		setAdjustingId(item.id)
		try {
			await save.mutateAsync({
				id: item.id,
				payload: { ...toMenuPayload(menuFormValues(item)), stock: nextStock },
			})
		} catch {
			pushToast({ kind: "danger", title: `Stok ${item.name} belum tersimpan` })
		} finally {
			setAdjustingId(null)
		}
	}

	return (
		<>
			<Card className="min-w-0 overflow-hidden">
				<MenuToolbar filters={filters} />
				<MenuContent
					list={list}
					dialogs={dialogs}
					onClear={filters.clear}
					onAdjustStock={(item, delta) => void adjustStock(item, delta)}
					adjustingId={adjustingId}
				/>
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

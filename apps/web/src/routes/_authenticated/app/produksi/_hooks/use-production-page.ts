import { asTab } from "../_schema/search.ts"
import { useMenuDialogs } from "./use-menu-dialogs.ts"
import { usePlanDialog } from "./use-plan-dialog.ts"
import { useProductionSearch } from "./use-production-search.ts"
import { useSaleDialog } from "./use-sale-dialog.ts"
import { useSalesImport } from "./use-sales-import.ts"
import { useSampleCsv } from "./use-sample-csv.ts"

export function useProductionPage() {
	const { tab, openTab } = useProductionSearch()
	return {
		tab,
		selectTab: (id: string) => void openTab(asTab(id)),
		plan: usePlanDialog(),
		menu: useMenuDialogs(),
		sale: useSaleDialog(),
		upload: useSalesImport(),
		sample: useSampleCsv(),
	}
}

export type ProductionPageModel = ReturnType<typeof useProductionPage>

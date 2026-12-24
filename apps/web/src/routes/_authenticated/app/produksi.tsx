import { createFileRoute } from "@tanstack/react-router"
import { Page, PageHead } from "@web/components/layout"
import { LineTabs } from "@web/components/ui"
import type { ReactElement } from "react"
import { HeadActions } from "./produksi/_components/head-actions.tsx"
import { MenuTab } from "./produksi/_components/menu/menu-tab.tsx"
import { PlanDialog } from "./produksi/_components/priority/plan-dialog.tsx"
import { PriorityTab } from "./produksi/_components/priority/priority-tab.tsx"
import { SalesTab } from "./produksi/_components/sales/sales-tab.tsx"
import { WeightsTab } from "./produksi/_components/weights/weights-tab.tsx"
import { useProductionPage } from "./produksi/_hooks/use-production-page.ts"
import { productionSearchSchema, TAB_ITEMS } from "./produksi/_schema/search.ts"
import { setPlanDialog } from "./produksi/_stores/plan-dialog-store.ts"

export const Route = createFileRoute("/_authenticated/app/produksi")({
	validateSearch: productionSearchSchema,
	onLeave: () => setPlanDialog(false),
	component: ProductionPage,
})

const TAB_VIEWS = {
	prioritas: PriorityTab,
	menu: MenuTab,
	penjualan: SalesTab,
	bobot: WeightsTab,
}

function ProductionPage(): ReactElement {
	const page = useProductionPage()
	const TabView = TAB_VIEWS[page.tab]
	return (
		<Page>
			<PageHead
				title="Produksi"
				subtitle="Berapa porsi tiap menu yang perlu dibuat besok, supaya tidak kehabisan dan tidak ada yang basi."
				actions={<HeadActions page={page} />}
			/>
			<LineTabs
				label="Bagian produksi"
				items={TAB_ITEMS}
				value={page.tab}
				onChange={page.selectTab}
				panelClassName="mt-5"
			>
				<TabView page={page} />
			</LineTabs>
			<PlanDialog plan={page.plan} />
		</Page>
	)
}

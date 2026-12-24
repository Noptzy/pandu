import { getRouteApi } from "@tanstack/react-router"
import { DEFAULT_TAB, type ProductionSearch, type ProductionTab } from "../_schema/search.ts"

const productionRoute = getRouteApi("/_authenticated/app/produksi")

export function useProductionSearch() {
	const search = productionRoute.useSearch()
	const navigate = productionRoute.useNavigate()
	return {
		search,
		tab: search.tab ?? DEFAULT_TAB,
		openTab: (tab: ProductionTab) => navigate({ search: tab === DEFAULT_TAB ? {} : { tab } }),
		patch: (changes: Partial<ProductionSearch>) =>
			navigate({ search: (previous) => ({ ...previous, ...changes }), replace: true }),
	}
}

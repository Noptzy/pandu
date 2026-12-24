import type { QueryClient } from "@tanstack/react-query"
import { watchlistQueryOptions } from "@web/libs/api"
import { businessQueryOptions } from "@web/libs/auth"
import { loadPetaData } from "@web/routes/peta/_data/peta-loader.ts"

export async function loadDashboardMap(queryClient: QueryClient): Promise<void> {
	void queryClient.prefetchQuery(businessQueryOptions())
	void queryClient.prefetchQuery(watchlistQueryOptions())
	await loadPetaData(queryClient)
}

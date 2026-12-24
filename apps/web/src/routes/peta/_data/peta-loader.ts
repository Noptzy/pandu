import type { QueryClient } from "@tanstack/react-query"
import {
	AREA_PROFILE,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
	withDeadline,
} from "@web/libs/api"

export const LOADER_DEADLINE_MS = 10_000

function warmMapChunk(): void {
	import("@web/components/features/map/map-controller.ts").catch(() => undefined)
}

function listQueries(queryClient: QueryClient) {
	return [
		queryClient.ensureQueryData(areaListQueryOptions(AREA_PROFILE.coffee)),
		queryClient.ensureQueryData(areaListQueryOptions(AREA_PROFILE.eatery)),
	]
}

export async function loadPetaData(queryClient: QueryClient): Promise<void> {
	warmMapChunk()
	await withDeadline(
		Promise.all([
			...listQueries(queryClient),
			queryClient.ensureQueryData(mapAreasQueryOptions()),
			queryClient.ensureQueryData(mapPointsQueryOptions()),
		]),
		LOADER_DEADLINE_MS,
	)
}

export async function loadPetaList(queryClient: QueryClient): Promise<void> {
	queryClient.prefetchQuery(mapAreasQueryOptions())
	queryClient.prefetchQuery(mapPointsQueryOptions())
	await withDeadline(Promise.all(listQueries(queryClient)), LOADER_DEADLINE_MS)
	warmMapChunk()
}

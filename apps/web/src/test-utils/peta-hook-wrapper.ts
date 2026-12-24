import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import {
	AREA_PROFILE,
	type AreaSummary,
	areaListQueryOptions,
	mapAreasQueryOptions,
	mapPointsQueryOptions,
} from "@web/libs/api"
import { createElement, type ReactNode } from "react"
import { buildMapAreas, buildMapPoints, buildSummaries } from "./peta-fixtures.ts"

type Overrides = { coffee?: AreaSummary[]; eatery?: AreaSummary[] }

export function createPetaWrapper(count = 30, overrides: Overrides = {}) {
	const queryClient = new QueryClient({
		defaultOptions: { queries: { retry: false, retryDelay: 1 } },
	})
	queryClient.setQueryData(
		areaListQueryOptions(AREA_PROFILE.coffee).queryKey,
		overrides.coffee ?? buildSummaries(count, "coffee"),
	)
	queryClient.setQueryData(
		areaListQueryOptions(AREA_PROFILE.eatery).queryKey,
		overrides.eatery ?? buildSummaries(count, "eatery"),
	)
	queryClient.setQueryData(mapAreasQueryOptions().queryKey, buildMapAreas(count))
	queryClient.setQueryData(mapPointsQueryOptions().queryKey, buildMapPoints())
	const wrapper = (props: { children: ReactNode }) =>
		createElement(QueryClientProvider, { client: queryClient }, props.children)
	return { queryClient, wrapper }
}

import { queryOptions } from "@tanstack/react-query"
import type { AreaProfile } from "./area-types.ts"
import { api } from "./client.ts"
import { queryKeys } from "./keys.ts"
import { requireMapAreas, requireMapPoints } from "./map-shape.ts"
import { STALE_TIME, shouldRetry } from "./query-policy.ts"
import { unwrap, unwrapBody, unwrapList } from "./unwrap.ts"

export function areaListQueryOptions(profile: AreaProfile) {
	return queryOptions({
		queryKey: queryKeys.areas.list(profile),
		queryFn: async ({ signal }) =>
			unwrapList(await api.GET("/areas", { params: { query: { profile } }, signal })),
		staleTime: STALE_TIME.scores,
		retry: shouldRetry,
	})
}

export function areaDetailQueryOptions(id: number, profile: AreaProfile) {
	return queryOptions({
		queryKey: queryKeys.areas.detail(id, profile),
		queryFn: async ({ signal }) =>
			unwrap(
				await api.GET("/areas/{id}", { params: { path: { id }, query: { profile } }, signal }),
			),
		staleTime: STALE_TIME.scores,
		retry: shouldRetry,
	})
}

export function areaCompareQueryOptions(ids: readonly number[], profile: AreaProfile) {
	return queryOptions({
		queryKey: queryKeys.areas.compare(ids, profile),
		queryFn: async ({ signal }) =>
			unwrap(
				await api.GET("/areas/compare", {
					params: { query: { ids: ids.join(","), profile } },
					signal,
				}),
			),
		staleTime: STALE_TIME.scores,
		retry: shouldRetry,
	})
}

export function mapPointsQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.map.points,
		queryFn: async ({ signal }) =>
			requireMapPoints(unwrapBody(await api.GET("/map/points", { signal }))),
		staleTime: STALE_TIME.staticMap,
		retry: shouldRetry,
	})
}

export function mapAreasQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.map.areas,
		queryFn: async ({ signal }) =>
			requireMapAreas(unwrapBody(await api.GET("/map/areas", { signal }))),
		staleTime: STALE_TIME.staticMap,
		retry: shouldRetry,
	})
}

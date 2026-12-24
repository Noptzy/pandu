import { queryOptions } from "@tanstack/react-query"
import { api } from "./client.ts"
import { queryKeys } from "./keys.ts"
import { shouldRetry } from "./query-policy.ts"
import type { components } from "./schema.d.ts"
import { unwrapList } from "./unwrap.ts"

export type WatchlistItem = components["schemas"]["WatchlistResponse"]

export type WatchlistProfile = WatchlistItem["profile"]

export function watchlistQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.watchlist.list,
		queryFn: async ({ signal }) => unwrapList(await api.GET("/watchlist", { signal })),
		retry: shouldRetry,
	})
}

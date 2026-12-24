import { queryOptions } from "@tanstack/react-query"
import { api, shouldRetry, unwrap } from "@web/libs/api"
import { authKeys } from "./keys.ts"

export function businessQueryOptions() {
	return queryOptions({
		queryKey: authKeys.business,
		queryFn: async ({ signal }) => unwrap(await api.GET("/business", { signal })),
		staleTime: 60_000,
		retry: shouldRetry,
	})
}

import { queryOptions } from "@tanstack/react-query"
import type { SessionData } from "@web/libs/api"
import { ApiError, api, shouldRetry, unwrap } from "@web/libs/api"
import { authKeys } from "./keys.ts"

const UNAUTHORIZED = 401
const SESSION_STALE_MS = 5 * 60_000
export const SESSION_CHECK_TIMEOUT_MS = 5_000

async function fetchSession(signal: AbortSignal): Promise<SessionData | null> {
	const result = await api.GET("/auth/me", { signal, timeoutMs: SESSION_CHECK_TIMEOUT_MS })
	if (result.error instanceof ApiError && result.error.status === UNAUTHORIZED) return null
	return unwrap(result)
}

export function sessionQueryOptions() {
	return queryOptions({
		queryKey: authKeys.session,
		queryFn: ({ signal }) => fetchSession(signal),
		staleTime: SESSION_STALE_MS,
		retry: shouldRetry,
	})
}

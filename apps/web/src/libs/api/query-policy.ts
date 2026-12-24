import { ApiError, NETWORK_REASON, NetworkError } from "./errors.ts"

const MINUTE_MS = 60_000
const DAY_MS = 24 * 60 * MINUTE_MS
const SERVER_ERROR_START = 500

export const MAX_RETRIES = 2

export const STALE_TIME = {
	scores: 10 * MINUTE_MS,
	staticMap: DAY_MS,
} as const

export function shouldRetry(failureCount: number, error: unknown): boolean {
	if (failureCount >= MAX_RETRIES) return false
	if (error instanceof NetworkError) return error.reason === NETWORK_REASON.network
	return error instanceof ApiError && error.status >= SERVER_ERROR_START
}

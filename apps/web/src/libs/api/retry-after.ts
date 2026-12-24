const SECONDS_ONLY = /^\d{1,9}$/

export function parseRetryAfter(value: string | null): number | null {
	const trimmed = value?.trim() ?? ""
	return SECONDS_ONLY.test(trimmed) ? Number(trimmed) : null
}

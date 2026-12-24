const MAX_SHOWN = 99

export function approvalBadge(count: number): string | null {
	if (!Number.isFinite(count) || count < 1) return null
	const whole = Math.floor(count)
	return whole > MAX_SHOWN ? `${MAX_SHOWN}+` : String(whole)
}

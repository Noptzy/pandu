const SECONDS_PER_MINUTE = 60

export function waitText(seconds: number): string {
	const whole = Number.isFinite(seconds) ? Math.max(1, Math.ceil(seconds)) : 1
	if (whole < SECONDS_PER_MINUTE) return `${whole} detik`
	return `${Math.ceil(whole / SECONDS_PER_MINUTE)} menit`
}

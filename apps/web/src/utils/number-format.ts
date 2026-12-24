const ONE_DECIMAL = new Intl.NumberFormat("id-ID", { maximumFractionDigits: 1 })
const WHOLE = new Intl.NumberFormat("id-ID", { maximumFractionDigits: 0 })
const THOUSAND = 1000

export const NO_VALUE = "-"

export function formatDecimal(value: number): string {
	return Number.isFinite(value) ? ONE_DECIMAL.format(value) : NO_VALUE
}

export function formatWhole(value: number): string {
	return Number.isFinite(value) ? WHOLE.format(value) : NO_VALUE
}

function formatScaled(value: number, unit: string): string {
	if (!Number.isFinite(value)) return NO_VALUE
	const safe = Math.max(0, value)
	return safe >= THOUSAND
		? `${WHOLE.format(Math.round(safe / THOUSAND))} ${unit}`
		: WHOLE.format(safe)
}

export function formatThousands(value: number): string {
	return formatScaled(value, "rb")
}

export function formatThousandsWords(value: number): string {
	return formatScaled(value, "ribu")
}

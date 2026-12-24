const LOCALE = "id-ID"
const ZONE = "Asia/Jakarta"

const whole = new Intl.NumberFormat(LOCALE, { maximumFractionDigits: 0 })
const oneDecimal = new Intl.NumberFormat(LOCALE, { maximumFractionDigits: 1 })
const longDate = new Intl.DateTimeFormat(LOCALE, {
	weekday: "long",
	day: "numeric",
	month: "long",
	timeZone: "UTC",
})
const shortDate = new Intl.DateTimeFormat(LOCALE, {
	day: "numeric",
	month: "short",
	year: "numeric",
	timeZone: "UTC",
})
const dayOfJakarta = new Intl.DateTimeFormat("en-CA", { timeZone: ZONE })

export function formatCount(value: number): string {
	return whole.format(value)
}

export function formatRate(value: number): string {
	return oneDecimal.format(value)
}

export function formatRupiah(value: number): string {
	return `Rp${whole.format(value)}`
}

export function formatDecimal(value: number, digits = 2): string {
	return value.toFixed(digits).replace(".", ",")
}

export function marginPercent(price: number, cost: number): number {
	return price > 0 ? Math.round(((price - cost) / price) * 100) : 0
}

function fromIsoDay(day: string): Date | null {
	const parsed = new Date(`${day}T00:00:00Z`)
	return Number.isNaN(parsed.getTime()) ? null : parsed
}

export function formatLongDate(day: string): string {
	const date = fromIsoDay(day)
	return date ? longDate.format(date) : day
}

export function formatShortDate(day: string): string {
	const date = fromIsoDay(day)
	return date ? shortDate.format(date) : day
}

export function jakartaDay(now: Date = new Date(), daysAgo = 0): string {
	return dayOfJakarta.format(new Date(now.getTime() - daysAgo * 86_400_000))
}

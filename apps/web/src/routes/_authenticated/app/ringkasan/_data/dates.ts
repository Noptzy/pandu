import { jakartaDay } from "@web/routes/_authenticated/app/produksi/_data/format.ts"

const LOCALE = "id-ID"
const ZONE = "Asia/Jakarta"

const full = new Intl.DateTimeFormat(LOCALE, {
	weekday: "long",
	day: "numeric",
	month: "long",
	year: "numeric",
	timeZone: ZONE,
})
const brief = new Intl.DateTimeFormat(LOCALE, { day: "numeric", month: "short", timeZone: ZONE })

export function todayLabel(now: Date): string {
	return full.format(now)
}

export function shortToday(now: Date): string {
	return brief.format(now)
}

export function isSameDay(timestamp: string, now: Date): boolean {
	const moment = new Date(timestamp)
	return !Number.isNaN(moment.getTime()) && jakartaDay(moment) === jakartaDay(now)
}

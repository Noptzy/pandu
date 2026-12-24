import { CHAT_COPY } from "../_constants/chat-copy.ts"

const CLOCK = new Intl.DateTimeFormat("id-ID", {
	hour: "2-digit",
	minute: "2-digit",
	timeZone: "Asia/Jakarta",
})
const DAY_KEY = new Intl.DateTimeFormat("en-CA", { dateStyle: "short", timeZone: "Asia/Jakarta" })
const MINUTE_MS = 60_000
const DAY_MS = 24 * 60 * MINUTE_MS

type MomentLength = "short" | "long"

function dayText(at: Date, now: Date, month: MomentLength): string {
	const isThisYear = DAY_KEY.format(at).slice(0, 4) === DAY_KEY.format(now).slice(0, 4)
	return new Intl.DateTimeFormat("id-ID", {
		day: "numeric",
		month,
		timeZone: "Asia/Jakarta",
		...(!isThisYear && { year: "numeric" }),
	}).format(at)
}

function parse(iso: string | null | undefined): Date | null {
	const at = new Date(iso ?? Number.NaN)
	return Number.isNaN(at.getTime()) ? null : at
}

function isNow(at: Date, now: Date): boolean {
	return Math.abs(now.getTime() - at.getTime()) < MINUTE_MS
}

function capitalized(text: string): string {
	return text.charAt(0).toUpperCase() + text.slice(1)
}

export function decidedMoment(iso: string | null | undefined, now: Date): string {
	const at = parse(iso)
	if (!at) return ""
	if (isNow(at, now)) return CHAT_COPY.justNow
	const day = DAY_KEY.format(at)
	if (day === DAY_KEY.format(now)) return CLOCK.format(at)
	const yesterday = DAY_KEY.format(new Date(now.getTime() - DAY_MS))
	if (day === yesterday) return `${CHAT_COPY.yesterday} ${CLOCK.format(at)}`
	return dayText(at, now, "short")
}

export function conversationMoment(iso: string, now: Date): string {
	const at = parse(iso)
	if (!at) return ""
	if (isNow(at, now)) return capitalized(CHAT_COPY.justNow)
	const day = DAY_KEY.format(at)
	if (day === DAY_KEY.format(now)) return `${capitalized(CHAT_COPY.today)}, ${CLOCK.format(at)}`
	const yesterday = DAY_KEY.format(new Date(now.getTime() - DAY_MS))
	if (day === yesterday) return `${capitalized(CHAT_COPY.yesterday)}, ${CLOCK.format(at)}`
	return dayText(at, now, "long")
}

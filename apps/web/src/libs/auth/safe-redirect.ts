import { isUnder } from "./path-match.ts"

const PROBE_ORIGIN = "http://pandu.invalid"
const BLOCKED_PREFIXES = ["/masuk", "/daftar", "/lupa-kata-sandi", "/atur-ulang-kata-sandi"]
const WHITESPACE = /\s/u
const DELETE_CODE = 0x7f
const FIRST_PRINTABLE_CODE = 0x20

function parseAgainstProbe(value: string): URL | null {
	try {
		return new URL(value, PROBE_ORIGIN)
	} catch {
		return null
	}
}

function hasUnsafeCharacter(value: string, rejectWhitespace: boolean): boolean {
	for (const character of value) {
		const code = character.codePointAt(0) ?? 0
		if (character === "\\" || code < FIRST_PRINTABLE_CODE || code === DELETE_CODE) return true
		if (rejectWhitespace && WHITESPACE.test(character)) return true
	}
	return false
}

function isBlockedPath(pathname: string): boolean {
	return BLOCKED_PREFIXES.some((prefix) => isUnder(pathname, prefix))
}

function decodesToUnsafePath(pathname: string): boolean {
	try {
		const decoded = decodeURIComponent(pathname)
		return decoded.startsWith("//") || hasUnsafeCharacter(decoded, false)
	} catch {
		return true
	}
}

export function safeRedirect(value: unknown): string | null {
	if (typeof value !== "string") return null
	if (!value.startsWith("/") || value.startsWith("//") || hasUnsafeCharacter(value, true))
		return null
	const parsed = parseAgainstProbe(value)
	if (!parsed || parsed.origin !== PROBE_ORIGIN) return null
	if (isBlockedPath(parsed.pathname) || decodesToUnsafePath(parsed.pathname)) return null
	return `${parsed.pathname}${parsed.search}${parsed.hash}`
}

const RETAKE_PARAM = "ulang"
const RETAKE_VALUE = "ya"

export type WelcomeSearch = { ulang?: typeof RETAKE_VALUE }

export const WELCOME_RETAKE_SEARCH: WelcomeSearch = { ulang: RETAKE_VALUE }

export function validateWelcomeSearch(search: Record<string, unknown>): WelcomeSearch {
	return search[RETAKE_PARAM] === RETAKE_VALUE ? WELCOME_RETAKE_SEARCH : {}
}

export function isRetakeHref(href: string): boolean {
	const [beforeHash = ""] = href.split("#")
	const query = beforeHash.slice(beforeHash.indexOf("?") + 1)
	return beforeHash.includes("?") && new URLSearchParams(query).get(RETAKE_PARAM) === RETAKE_VALUE
}

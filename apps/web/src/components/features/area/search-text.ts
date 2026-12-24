const COMBINING_MARKS = /\p{M}/gu
const WHITESPACE = /\s+/g

export function normalizeSearch(text: string): string {
	return text
		.normalize("NFD")
		.replace(COMBINING_MARKS, "")
		.toLowerCase()
		.replace(WHITESPACE, " ")
		.trim()
}

export function matchesSearch(name: string, normalizedQuery: string): boolean {
	return normalizedQuery === "" || normalizeSearch(name).includes(normalizedQuery)
}

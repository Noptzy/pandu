const MAX_LETTERS = 2

export function businessInitials(name: string): string {
	return name
		.split(/\s+/)
		.map((word) => Array.from(word)[0] ?? "")
		.filter(Boolean)
		.slice(0, MAX_LETTERS)
		.join("")
		.toUpperCase()
}

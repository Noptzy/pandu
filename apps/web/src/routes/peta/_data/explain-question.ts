function listed(names: readonly string[]): string {
	if (names.length <= 2) return names.join(" dan ")
	return `${names.slice(0, -1).join(", ")}, dan ${names.at(-1)}`
}

export function explainQuestion(names: readonly string[], profileLabel: string): string {
	return `Jelaskan perbandingan ${listed(names)} untuk ${profileLabel}`
}

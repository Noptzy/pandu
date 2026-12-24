export const ASK_MAX_LENGTH = 300

export function normalizeQuestion(text: string): string {
	return text.trim().slice(0, ASK_MAX_LENGTH).trim()
}

import { PASSWORD_MIN_LENGTH } from "../_schema/auth-fields.ts"
import { codePointLength } from "../_schema/email-rules.ts"

const STRONG_LENGTH = 16
const LETTER = /\p{Alphabetic}/u
const DIGIT = /\d/

export type PasswordLevel = 0 | 1 | 2 | 3

export function passwordLevel(password: string): PasswordLevel {
	const length = codePointLength(password)
	if (length === 0) return 0
	if (length < PASSWORD_MIN_LENGTH) return 1
	const isMixed = DIGIT.test(password) && LETTER.test(password)
	return length >= STRONG_LENGTH || isMixed ? 3 : 2
}

export function passwordWords(password: string): string {
	const words: Record<PasswordLevel, string> = {
		0: `Minimal ${PASSWORD_MIN_LENGTH} karakter`,
		1: `Kurang ${PASSWORD_MIN_LENGTH - codePointLength(password)} karakter lagi`,
		2: "Cukup, lebih kuat kalau ada angka",
		3: "Kuat",
	}
	return words[passwordLevel(password)]
}

import { z } from "zod"
import {
	AUTH_MESSAGES,
	BUSINESS_NAME_MESSAGES,
	type NameMessages,
	PERSON_NAME_MESSAGES,
} from "./auth-messages.ts"
import { codePointLength, EMAIL_MAX_LENGTH, isEmailFormatValid } from "./email-rules.ts"

export const NAME_MAX_LENGTH = 80
export const NAME_MIN_LETTERS = 2
export const PASSWORD_MIN_LENGTH = 12
export const PASSWORD_MAX_LENGTH = 128

const CONTROL_CHARACTER = /\p{Cc}/u
const LETTER = /\p{Alphabetic}/gu

export function nameProblem(raw: string, messages: NameMessages): string | null {
	const value = raw.trim()
	if (!value) return messages.required
	if (CONTROL_CHARACTER.test(value)) return messages.invalid
	if (codePointLength(value) > NAME_MAX_LENGTH) return messages.tooLong
	if ((value.match(LETTER)?.length ?? 0) < NAME_MIN_LETTERS) return messages.tooShort
	return null
}

export function emailProblem(raw: string): string | null {
	const value = raw.trim()
	if (!value) return AUTH_MESSAGES.emailRequired
	if (codePointLength(value) > EMAIL_MAX_LENGTH) return AUTH_MESSAGES.emailTooLong
	return isEmailFormatValid(value) ? null : AUTH_MESSAGES.emailInvalid
}

export function newPasswordProblem(raw: string): string | null {
	if (!raw.trim()) return AUTH_MESSAGES.passwordRequired
	const length = codePointLength(raw)
	if (length < PASSWORD_MIN_LENGTH) return AUTH_MESSAGES.passwordTooShort
	return length > PASSWORD_MAX_LENGTH ? AUTH_MESSAGES.passwordTooLong : null
}

export function existingPasswordProblem(raw: string): string | null {
	return raw.trim() ? null : AUTH_MESSAGES.passwordRequired
}

function textSchema(problem: (value: string) => string | null) {
	return z.string().superRefine((value, context) => {
		const message = problem(value)
		if (message) context.addIssue({ code: "custom", message })
	})
}

export const personNameSchema = textSchema((value) => nameProblem(value, PERSON_NAME_MESSAGES))
export const businessNameSchema = textSchema((value) => nameProblem(value, BUSINESS_NAME_MESSAGES))
export const emailSchema = textSchema(emailProblem)
export const newPasswordSchema = textSchema(newPasswordProblem)
export const existingPasswordSchema = textSchema(existingPasswordProblem)

export const agreementSchema = z.boolean().refine((value) => value, {
	message: AUTH_MESSAGES.agreementRequired,
})

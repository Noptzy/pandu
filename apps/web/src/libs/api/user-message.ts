import { ApiError, type ApiErrorCode, UNKNOWN_CODE } from "./errors.ts"
import { FIELD_MESSAGES } from "./field-messages.ts"
import { waitText } from "./wait-text.ts"

export const USER_MESSAGES = {
	unavailable: "Layanan sedang bermasalah, coba lagi sebentar.",
	notFound: "Data tidak ditemukan.",
	tooManyRequests: "Terlalu sering mencoba, tunggu sebentar.",
	sessionExpired: "Sesi kamu sudah habis. Silakan masuk lagi.",
	forbidden: "Kamu tidak punya akses ke bagian ini.",
	conflict: "Data ini baru saja berubah. Muat ulang halaman lalu coba lagi.",
	rejected: "Permintaan tidak bisa diproses. Muat ulang halaman lalu coba lagi.",
	invalid: "Ada isian yang belum benar. Periksa lagi lalu coba kirim ulang.",
	invalidField: "Isian ini belum benar. Periksa lagi.",
} as const

const CLIENT_ERROR_START = 400
const SERVER_ERROR_START = 500
const UNPROCESSABLE = 422
const CONFLICT = 409
const TOO_MANY_REQUESTS = 429

const STATUS_MESSAGES = new Map<number, string>([
	[401, USER_MESSAGES.sessionExpired],
	[403, USER_MESSAGES.forbidden],
	[404, USER_MESSAGES.notFound],
	[CONFLICT, USER_MESSAGES.conflict],
	[UNPROCESSABLE, USER_MESSAGES.invalid],
	[TOO_MANY_REQUESTS, USER_MESSAGES.tooManyRequests],
])

const CODE_MESSAGES: Record<ApiErrorCode, string> = {
	UNAUTHORIZED: USER_MESSAGES.sessionExpired,
	FORBIDDEN: USER_MESSAGES.forbidden,
	CONFLICT: USER_MESSAGES.conflict,
	TOO_MANY_REQUESTS: USER_MESSAGES.tooManyRequests,
	NOT_FOUND: USER_MESSAGES.notFound,
	BAD_REQUEST: USER_MESSAGES.rejected,
	VALIDATION_FAILED: USER_MESSAGES.invalid,
	UNAVAILABLE: USER_MESSAGES.unavailable,
	INTERNAL_ERROR: USER_MESSAGES.unavailable,
	[UNKNOWN_CODE]: USER_MESSAGES.rejected,
}

function fieldMessage(code: string): string {
	return FIELD_MESSAGES.get(code) ?? USER_MESSAGES.invalidField
}

function unprocessableMessage(error: ApiError): string {
	const [first, second] = error.errors
	return first && !second ? fieldMessage(first.code) : USER_MESSAGES.invalid
}

function conflictMessage(error: ApiError): string {
	const [first, second] = error.errors
	return first && !second ? fieldMessage(first.code) : USER_MESSAGES.conflict
}

function tooManyMessage(error: ApiError): string {
	if (error.retryAfter === null) return USER_MESSAGES.tooManyRequests
	return `Terlalu sering mencoba. Coba lagi dalam ${waitText(error.retryAfter)}.`
}

function apiErrorMessage(error: ApiError): string {
	if (error.status < CLIENT_ERROR_START || error.status >= SERVER_ERROR_START) {
		return USER_MESSAGES.unavailable
	}
	if (error.status === UNPROCESSABLE) return unprocessableMessage(error)
	if (error.status === CONFLICT) return conflictMessage(error)
	if (error.status === TOO_MANY_REQUESTS) return tooManyMessage(error)
	return STATUS_MESSAGES.get(error.status) ?? CODE_MESSAGES[error.code]
}

export function toUserMessage(error: unknown): string {
	return error instanceof ApiError ? apiErrorMessage(error) : USER_MESSAGES.unavailable
}

export function toFieldMessages(error: unknown): Record<string, string> {
	if (!(error instanceof ApiError)) return {}
	if (error.status !== UNPROCESSABLE && error.status !== CONFLICT) return {}
	const messages = new Map<string, string>()
	for (const issue of error.errors) {
		if (issue.field !== null && !messages.has(issue.field)) {
			messages.set(issue.field, fieldMessage(issue.code))
		}
	}
	return Object.fromEntries(messages)
}

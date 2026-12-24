import { ApiError, toFieldMessages, toUserMessage } from "@web/libs/api"

const UNAUTHORIZED = 401
const TOO_MANY_REQUESTS = 429
const DEFAULT_RETRY_SECONDS = 10

export const WRONG_CREDENTIALS = "Email atau kata sandi salah. Periksa lagi lalu coba masuk."
export const TOO_MANY_ATTEMPTS = "Terlalu sering mencoba. Tombolnya aktif lagi sebentar lagi."

export type AuthFeedback = {
	fields: Record<string, string>
	message: string | null
	retryAfter: number | null
}

export function authFeedback(error: unknown): AuthFeedback {
	if (error instanceof ApiError && error.status === UNAUTHORIZED) {
		return { fields: {}, message: WRONG_CREDENTIALS, retryAfter: null }
	}
	if (error instanceof ApiError && error.status === TOO_MANY_REQUESTS) {
		return {
			fields: {},
			message: TOO_MANY_ATTEMPTS,
			retryAfter: error.retryAfter ?? DEFAULT_RETRY_SECONDS,
		}
	}
	const fields = toFieldMessages(error)
	if (Object.keys(fields).length > 0) return { fields, message: null, retryAfter: null }
	return { fields: {}, message: toUserMessage(error), retryAfter: null }
}

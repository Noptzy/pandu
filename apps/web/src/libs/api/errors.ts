import type { components } from "./schema.d.ts"

export type ErrorCode = components["schemas"]["ErrorCode"]

export const UNKNOWN_CODE = "UNKNOWN"

export type ApiErrorCode = ErrorCode | typeof UNKNOWN_CODE

export type FieldIssue = {
	field: string | null
	code: string
}

export const NETWORK_REASON = {
	network: "network",
	timeout: "timeout",
	aborted: "aborted",
} as const

export type NetworkErrorReason = (typeof NETWORK_REASON)[keyof typeof NETWORK_REASON]

const KNOWN_CODES: Record<ErrorCode, true> = {
	UNAUTHORIZED: true,
	FORBIDDEN: true,
	CONFLICT: true,
	TOO_MANY_REQUESTS: true,
	NOT_FOUND: true,
	BAD_REQUEST: true,
	VALIDATION_FAILED: true,
	UNAVAILABLE: true,
	INTERNAL_ERROR: true,
}

export function isErrorCode(value: unknown): value is ErrorCode {
	return typeof value === "string" && Object.hasOwn(KNOWN_CODES, value)
}

export type ApiErrorInit = {
	status: number
	code: ApiErrorCode
	requestId: string | null
	errors: readonly FieldIssue[]
	retryAfter?: number | null
}

export class ApiError extends Error {
	readonly status: number
	readonly code: ApiErrorCode
	readonly requestId: string | null
	readonly errors: readonly FieldIssue[]
	readonly retryAfter: number | null

	constructor(init: ApiErrorInit) {
		super("Permintaan ke layanan gagal.")
		this.name = "ApiError"
		this.status = init.status
		this.code = init.code
		this.requestId = init.requestId
		this.errors = init.errors
		this.retryAfter = init.retryAfter ?? null
	}
}

export class NetworkError extends Error {
	readonly reason: NetworkErrorReason

	constructor(reason: NetworkErrorReason, cause?: unknown) {
		super("Layanan tidak terjangkau.", { cause })
		this.name = "NetworkError"
		this.reason = reason
	}
}

export function malformedResponseError(status = 200): ApiError {
	return new ApiError({ status, code: UNKNOWN_CODE, requestId: null, errors: [] })
}

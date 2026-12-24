import { ApiError } from "./errors.ts"
import type { ApiResult } from "./request-types.ts"

const KEY_REUSED = "IDEMPOTENCY_KEY_REUSED"
const UUID_BYTES = 16
const VERSION_BYTE = 6
const VARIANT_BYTE = 8

export type RequestKey = {
	send: <TData>(
		request: (idempotencyKey: string) => Promise<ApiResult<TData>>,
	) => Promise<ApiResult<TData>>
}

function randomUuid(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(UUID_BYTES))
	bytes[VERSION_BYTE] = ((bytes[VERSION_BYTE] ?? 0) & 0x0f) | 0x40
	bytes[VARIANT_BYTE] = ((bytes[VARIANT_BYTE] ?? 0) & 0x3f) | 0x80
	const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("")
	return hex.replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, "$1-$2-$3-$4-$5")
}

function wasReused(error: unknown): boolean {
	return error instanceof ApiError && error.errors.some((issue) => issue.code === KEY_REUSED)
}

export function createRequestKey(): RequestKey {
	let key = randomUuid()
	return {
		send: async (request) => {
			const result = await request(key)
			if (!result.error || wasReused(result.error)) key = randomUuid()
			return result
		},
	}
}

import { malformedResponseError } from "./errors.ts"
import { isRecord } from "./is-record.ts"
import type { ApiResult } from "./request-types.ts"

function takeBody<TBody>(result: ApiResult<TBody>): TBody {
	if (result.error) throw result.error
	return result.data
}

export function unwrapBody<TBody>(result: ApiResult<TBody>): TBody {
	const body = takeBody(result)
	if (!isRecord(body)) throw malformedResponseError()
	return body
}

export function unwrap<TData>(result: ApiResult<{ data: TData }>): TData {
	const body = takeBody(result)
	if (!isRecord(body) || body.data === null || body.data === undefined) {
		throw malformedResponseError()
	}
	return body.data
}

export function unwrapList<TItem>(result: ApiResult<{ data: TItem[] }>): TItem[] {
	const body = takeBody(result)
	if (!isRecord(body) || !Array.isArray(body.data)) throw malformedResponseError()
	return body.data
}

export function unwrapPage<TItem, TMeta>(
	result: ApiResult<{ data: TItem[]; meta: TMeta }>,
): { data: TItem[]; meta: TMeta } {
	const body = takeBody(result)
	if (!isRecord(body) || !Array.isArray(body.data) || !isRecord(body.meta)) {
		throw malformedResponseError()
	}
	return body
}

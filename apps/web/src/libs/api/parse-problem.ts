import { type ApiErrorCode, type FieldIssue, isErrorCode, UNKNOWN_CODE } from "./errors.ts"
import { isRecord } from "./is-record.ts"

export type ProblemInfo = {
	code: ApiErrorCode
	requestId: string | null
	errors: FieldIssue[]
}

export type ParsedJson = { ok: true; value: unknown } | { ok: false }

export function tryParseJson(text: string): ParsedJson {
	try {
		return { ok: true, value: JSON.parse(text) }
	} catch {
		return { ok: false }
	}
}

function fieldOf(location: string): string | null {
	const separator = location.indexOf(".")
	return separator === -1 ? null : location.slice(separator + 1) || null
}

function toFieldIssue(entry: unknown): FieldIssue | null {
	if (!isRecord(entry) || typeof entry.code !== "string") return null
	const location = typeof entry.location === "string" ? entry.location : ""
	return { field: fieldOf(location), code: entry.code }
}

function toFieldIssues(value: unknown): FieldIssue[] {
	if (!Array.isArray(value)) return []
	return value.map(toFieldIssue).filter((issue) => issue !== null)
}

export function readProblem(text: string): ProblemInfo {
	const parsed = tryParseJson(text)
	if (!parsed.ok || !isRecord(parsed.value)) {
		return { code: UNKNOWN_CODE, requestId: null, errors: [] }
	}
	const body = parsed.value
	return {
		code: isErrorCode(body.code) ? body.code : UNKNOWN_CODE,
		requestId: typeof body.requestId === "string" ? body.requestId : null,
		errors: toFieldIssues(body.errors),
	}
}

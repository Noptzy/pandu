import { ApiError, toUserMessage } from "@web/libs/api"

const NOT_FOUND = 404
const SUPPORT_CODE = /^[\w-]{8,64}$/
const FINAL_STATUSES: ReadonlySet<number> = new Set([400, NOT_FOUND, 422])

export type ProblemView = {
	readonly message: string
	readonly retryable: boolean
}

export type CardProblemView = {
	readonly title: string
	readonly message: string
	readonly retryLabel: string
	readonly onRetry: (() => void) | null
	readonly resetLabel: string
	readonly onReset: (() => void) | null
}

export type CardProblemSource = {
	readonly error: unknown
	readonly missing: string
	readonly title: string
	readonly retryLabel: string
	readonly retry: () => void
	readonly resetLabel?: string
	readonly reset?: () => void
}

export function toProblemView(error: unknown, missing: string): ProblemView {
	if (!(error instanceof ApiError)) return { message: toUserMessage(error), retryable: true }
	if (error.status === NOT_FOUND) return { message: missing, retryable: false }
	return { message: toUserMessage(error), retryable: !FINAL_STATUSES.has(error.status) }
}

export function toCardProblem(source: CardProblemSource): CardProblemView {
	const problem = toProblemView(source.error, source.missing)
	return {
		title: source.title,
		message: problem.message,
		retryLabel: source.retryLabel,
		onRetry: problem.retryable ? source.retry : null,
		resetLabel: source.resetLabel ?? "",
		onReset: source.reset ?? null,
	}
}

export function toNoticeProblem(
	source: Pick<CardProblemSource, "title" | "resetLabel" | "reset">,
	message: string,
): CardProblemView {
	return {
		title: source.title,
		message,
		retryLabel: "",
		onRetry: null,
		resetLabel: source.resetLabel ?? "",
		onReset: source.reset ?? null,
	}
}

export function toSupportCode(error: unknown, label: string): string | null {
	if (!(error instanceof ApiError)) return null
	const id = error.requestId
	return id !== null && SUPPORT_CODE.test(id) ? `${label}: ${id}` : null
}

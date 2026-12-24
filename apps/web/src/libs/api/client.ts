import { buildUrl, type UrlParams } from "./build-url.ts"
import {
	ApiError,
	malformedResponseError,
	NETWORK_REASON,
	NetworkError,
	type NetworkErrorReason,
} from "./errors.ts"
import { readProblem, tryParseJson } from "./parse-problem.ts"
import type {
	ApiResult,
	GetArgs,
	GetData,
	GetPath,
	MutationArgs,
	MutationData,
	MutationPath,
} from "./request-types.ts"
import { parseRetryAfter } from "./retry-after.ts"

export const REQUEST_TIMEOUT_MS = 15_000

const NOT_MODIFIED = 304
const NO_CONTENT = 204
const ACCEPT = "application/json, application/geo+json, application/problem+json"
const JSON_TYPE = "application/json"
const NO_BODY = null

type GetOptions = { params?: UrlParams; signal?: AbortSignal; timeoutMs?: number }
type MutationOptions = { params?: UrlParams; signal?: AbortSignal; idempotencyKey?: string }

type Sender = (signal: AbortSignal) => Promise<Response>

function send(url: string, signal: AbortSignal, cache?: RequestCache): Promise<Response> {
	return fetch(url, {
		method: "GET",
		headers: { Accept: ACCEPT },
		credentials: "same-origin",
		cache,
		signal,
	})
}

async function fetchFresh(url: string, signal: AbortSignal): Promise<Response> {
	const response = await send(url, signal)
	return response.status === NOT_MODIFIED ? send(url, signal, "reload") : response
}

function mutationHeaders(idempotencyKey: string | undefined): Record<string, string> {
	const headers = { Accept: ACCEPT, "Content-Type": JSON_TYPE }
	return idempotencyKey ? { ...headers, "Idempotency-Key": idempotencyKey } : headers
}

function sendMutation(
	method: string,
	url: string,
	body: unknown,
	idempotencyKey: string | undefined,
): Sender {
	return (signal) =>
		fetch(url, {
			method,
			headers: mutationHeaders(idempotencyKey),
			credentials: "same-origin",
			body: body === undefined ? undefined : JSON.stringify(body),
			signal,
		})
}

async function readResult(response: Response): Promise<ApiResult<unknown>> {
	const text = await response.text()
	if (!response.ok) {
		return {
			error: new ApiError({
				status: response.status,
				...readProblem(text),
				retryAfter: parseRetryAfter(response.headers.get("Retry-After")),
			}),
		}
	}
	if (response.status === NO_CONTENT) return { data: NO_BODY }
	const parsed = tryParseJson(text)
	return parsed.ok ? { data: parsed.value } : { error: malformedResponseError(response.status) }
}

function networkReason(timedOut: boolean, external?: AbortSignal): NetworkErrorReason {
	if (timedOut) return NETWORK_REASON.timeout
	return external?.aborted ? NETWORK_REASON.aborted : NETWORK_REASON.network
}

function forwardAbort(source: AbortSignal | undefined, target: AbortController): () => void {
	if (!source) return () => undefined
	if (source.aborted) target.abort()
	const forward = () => target.abort()
	source.addEventListener("abort", forward, { once: true })
	return () => source.removeEventListener("abort", forward)
}

async function request(
	sender: Sender,
	external?: AbortSignal,
	timeoutMs = REQUEST_TIMEOUT_MS,
): Promise<ApiResult<unknown>> {
	const controller = new AbortController()
	let timedOut = false
	const timer = setTimeout(() => {
		timedOut = true
		controller.abort()
	}, timeoutMs)
	const stopForwarding = forwardAbort(external, controller)
	try {
		return await readResult(await sender(controller.signal))
	} catch (cause) {
		return { error: new NetworkError(networkReason(timedOut, external), cause) }
	} finally {
		clearTimeout(timer)
		stopForwarding()
	}
}

function get<P extends GetPath>(path: P, ...args: GetArgs<P>): Promise<ApiResult<GetData<P>>>
function get(path: string, options?: GetOptions): Promise<ApiResult<unknown>> {
	const url = buildUrl(path, options?.params)
	return request((signal) => fetchFresh(url, signal), options?.signal, options?.timeoutMs)
}

function mutate(
	method: string,
	path: string,
	body: unknown,
	options: MutationOptions | undefined,
): Promise<ApiResult<unknown>> {
	const url = buildUrl(path, options?.params)
	return request(sendMutation(method, url, body, options?.idempotencyKey), options?.signal)
}

function post<P extends MutationPath<"post">>(
	path: P,
	...args: MutationArgs<P, "post">
): Promise<ApiResult<MutationData<P, "post">>>
function post(path: string, body?: unknown, options?: MutationOptions) {
	return mutate("POST", path, body, options)
}

function put<P extends MutationPath<"put">>(
	path: P,
	...args: MutationArgs<P, "put">
): Promise<ApiResult<MutationData<P, "put">>>
function put(path: string, body?: unknown, options?: MutationOptions) {
	return mutate("PUT", path, body, options)
}

function patch<P extends MutationPath<"patch">>(
	path: P,
	...args: MutationArgs<P, "patch">
): Promise<ApiResult<MutationData<P, "patch">>>
function patch(path: string, body?: unknown, options?: MutationOptions) {
	return mutate("PATCH", path, body, options)
}

function del<P extends MutationPath<"delete">>(
	path: P,
	...args: MutationArgs<P, "delete">
): Promise<ApiResult<MutationData<P, "delete">>>
function del(path: string, body?: unknown, options?: MutationOptions) {
	return mutate("DELETE", path, body, options)
}

export const api = { GET: get, POST: post, PUT: put, PATCH: patch, DELETE: del }

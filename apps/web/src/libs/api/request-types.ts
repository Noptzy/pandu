import type { ApiError, NetworkError } from "./errors.ts"
import type { paths } from "./schema.d.ts"

export type GetPath = {
	[P in keyof paths]: paths[P] extends { get: object } ? P : never
}[keyof paths]

type GetOperation<P extends GetPath> = paths[P] extends { get: infer Op } ? Op : never

type QueryOf<Op> = Op extends { parameters: { query?: infer Q } } ? Exclude<Q, undefined> : never

type PathOf<Op> = Op extends { parameters: { path: infer Pa } } ? Pa : never

type QueryParam<Op> = [QueryOf<Op>] extends [never]
	? unknown
	: Op extends { parameters: { query: object } }
		? { query: QueryOf<Op> }
		: { query?: QueryOf<Op> }

type PathParam<Op> = [PathOf<Op>] extends [never] ? unknown : { path: PathOf<Op> }

type GetParams<P extends GetPath> = QueryParam<GetOperation<P>> & PathParam<GetOperation<P>>

export type GetArgs<P extends GetPath> = [keyof GetParams<P>] extends [never]
	? [options?: { signal?: AbortSignal; timeoutMs?: number }]
	: Record<never, never> extends GetParams<P>
		? [options?: { params?: GetParams<P>; signal?: AbortSignal; timeoutMs?: number }]
		: [options: { params: GetParams<P>; signal?: AbortSignal; timeoutMs?: number }]

export type GetData<P extends GetPath> =
	GetOperation<P> extends {
		responses: { 200: { content: infer C } }
	}
		? C[keyof C]
		: never

export type ApiResult<TData> =
	{ data: TData; error?: undefined } | { data?: undefined; error: ApiError | NetworkError }

export type MutationMethod = "post" | "put" | "patch" | "delete"

export type MutationPath<M extends MutationMethod> = {
	[P in keyof paths]: paths[P] extends { [K in M]: object } ? P : never
}[keyof paths]

type MutationOperation<P extends keyof paths, M extends MutationMethod> = paths[P] extends {
	[K in M]: infer Op
}
	? Op
	: never

export type MutationBody<P extends keyof paths, M extends MutationMethod> =
	MutationOperation<P, M> extends {
		requestBody: { content: { "application/json": infer B } }
	}
		? B
		: never

type SuccessContent<R> = R extends { 200: { content: infer C } }
	? C[keyof C]
	: R extends { 201: { content: infer C } }
		? C[keyof C]
		: null

export type MutationData<P extends keyof paths, M extends MutationMethod> =
	MutationOperation<P, M> extends { responses: infer R } ? SuccessContent<R> : never

type MutationPathParams<P extends keyof paths, M extends MutationMethod> = PathOf<
	MutationOperation<P, M>
>

type MutationOptionsArg<Pa> = [Pa] extends [never]
	? [options?: { signal?: AbortSignal; idempotencyKey?: string }]
	: [options: { params: { path: Pa }; signal?: AbortSignal; idempotencyKey?: string }]

type BodylessArgs<Pa> = [Pa] extends [never]
	? [body?: undefined, options?: { signal?: AbortSignal; idempotencyKey?: string }]
	: [body: undefined, ...MutationOptionsArg<Pa>]

export type MutationArgs<P extends keyof paths, M extends MutationMethod> = [
	MutationBody<P, M>,
] extends [never]
	? BodylessArgs<MutationPathParams<P, M>>
	: [body: MutationBody<P, M>, ...MutationOptionsArg<MutationPathParams<P, M>>]

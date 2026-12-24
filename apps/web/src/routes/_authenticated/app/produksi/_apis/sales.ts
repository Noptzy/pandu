import {
	keepPreviousData,
	type QueryClient,
	queryOptions,
	useMutation,
	useQueryClient,
} from "@tanstack/react-query"
import { api, queryKeys, shouldRetry, unwrap, unwrapPage, useRequestKey } from "@web/libs/api"
import type { components } from "@web/libs/api/schema.d.ts"

export type Sale = components["schemas"]["SaleResponse"]
export type SalePayload = components["schemas"]["CreateSaleRequest"]
export type ImportPreview = components["schemas"]["ImportPreviewResponse"]
export type ImportRow = components["schemas"]["ImportRowResponse"]
export type ImportFile = components["schemas"]["ImportPreviewRequest"]

export function salesListQueryOptions(query: { page: number; pageSize: number }) {
	return queryOptions({
		queryKey: queryKeys.sales.list(query),
		queryFn: async ({ signal }) =>
			unwrapPage(await api.GET("/sales", { params: { query }, signal })),
		placeholderData: keepPreviousData,
		retry: shouldRetry,
	})
}

export function duplicatesQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.sales.duplicates,
		queryFn: async ({ signal }) => unwrap(await api.GET("/sales/duplicates", { signal })),
		retry: shouldRetry,
	})
}

function refreshAfterSalesChange(client: QueryClient) {
	const keys = [queryKeys.sales.all, queryKeys.menu.all, queryKeys.production.all]
	return Promise.all(keys.map((queryKey) => client.invalidateQueries({ queryKey })))
}

export function useCreateSale() {
	const client = useQueryClient()
	const requestKey = useRequestKey()
	return useMutation({
		mutationKey: queryKeys.sales.create,
		mutationFn: async (input: SalePayload) =>
			unwrap(
				await requestKey.send((idempotencyKey) => api.POST("/sales", input, { idempotencyKey })),
			),
		onSuccess: () => refreshAfterSalesChange(client),
	})
}

export function usePreviewImport() {
	return useMutation({
		mutationKey: queryKeys.sales.preview,
		mutationFn: async (file: ImportFile) => unwrap(await api.POST("/sales/import/preview", file)),
		gcTime: 0,
	})
}

export function useCommitImport() {
	const client = useQueryClient()
	const requestKey = useRequestKey()
	return useMutation({
		mutationKey: queryKeys.sales.commit,
		mutationFn: async (token: string) =>
			unwrap(
				await requestKey.send((idempotencyKey) =>
					api.POST("/sales/import", { token }, { idempotencyKey }),
				),
			),
		onSuccess: () => refreshAfterSalesChange(client),
	})
}

export function useRequestRemoval() {
	const client = useQueryClient()
	const requestKey = useRequestKey()
	return useMutation({
		mutationKey: queryKeys.sales.requestRemoval,
		mutationFn: async () =>
			unwrap(
				await requestKey.send((idempotencyKey) =>
					api.POST("/sales/duplicates/removal-request", undefined, { idempotencyKey }),
				),
			),
		onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.approvals.all }),
	})
}

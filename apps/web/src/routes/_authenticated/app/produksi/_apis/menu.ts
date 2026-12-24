import {
	keepPreviousData,
	type QueryClient,
	queryOptions,
	useMutation,
	useQueryClient,
} from "@tanstack/react-query"
import { api, queryKeys, shouldRetry, unwrap, unwrapPage, useRequestKey } from "@web/libs/api"
import type { components } from "@web/libs/api/schema.d.ts"

export type MenuItem = components["schemas"]["MenuItemResponse"]
export type MenuPayload = components["schemas"]["CreateMenuItemRequest"]

export type MenuListQuery = {
	search?: string
	category?: string
	sort: "createdAt" | "name" | "margin" | "dailySales"
	order: "asc" | "desc"
	page: number
	pageSize: number
}

const OPTION_PAGE_SIZE = 100
const OPTION_MAX_PAGES = 5

export function menuListQueryOptions(query: MenuListQuery) {
	return queryOptions({
		queryKey: queryKeys.menu.list(query),
		queryFn: async ({ signal }) =>
			unwrapPage(await api.GET("/menu", { params: { query }, signal })),
		placeholderData: keepPreviousData,
		retry: shouldRetry,
	})
}

async function fetchAllMenu(signal: AbortSignal): Promise<MenuItem[]> {
	const items: MenuItem[] = []
	for (let page = 1; page <= OPTION_MAX_PAGES; page += 1) {
		const query = { sort: "name", order: "asc", page, pageSize: OPTION_PAGE_SIZE }
		const body = unwrapPage(await api.GET("/menu", { params: { query }, signal }))
		items.push(...body.data)
		if (!body.meta.hasNext) break
	}
	return items
}

export function menuOptionsQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.menu.options,
		queryFn: ({ signal }) => fetchAllMenu(signal),
		retry: shouldRetry,
	})
}

function refreshAfterMenuChange(client: QueryClient) {
	const keys = [queryKeys.menu.all, queryKeys.sales.all, queryKeys.production.all]
	return Promise.all(keys.map((queryKey) => client.invalidateQueries({ queryKey })))
}

export function useSaveMenu() {
	const client = useQueryClient()
	const requestKey = useRequestKey()
	return useMutation({
		mutationKey: queryKeys.menu.save,
		mutationFn: async (input: { id: string | null; payload: MenuPayload }) => {
			const { id, payload } = input
			if (id === null) {
				return unwrap(
					await requestKey.send((idempotencyKey) => api.POST("/menu", payload, { idempotencyKey })),
				)
			}
			return unwrap(await api.PATCH("/menu/{id}", payload, { params: { path: { id } } }))
		},
		onSuccess: () => refreshAfterMenuChange(client),
	})
}

export function useDeleteMenu() {
	const client = useQueryClient()
	return useMutation({
		mutationKey: queryKeys.menu.remove,
		mutationFn: async (id: string) => {
			const result = await api.DELETE("/menu/{id}", undefined, { params: { path: { id } } })
			if (result.error) throw result.error
		},
		onSuccess: () => refreshAfterMenuChange(client),
	})
}

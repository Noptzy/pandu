import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { createElement, type ReactElement, type ReactNode } from "react"

export function createTestQueryClient(): QueryClient {
	return new QueryClient({
		defaultOptions: {
			queries: { retry: false, retryDelay: 1, gcTime: Number.POSITIVE_INFINITY },
		},
	})
}

export function queryWrapper(client: QueryClient) {
	return (props: { children: ReactNode }): ReactElement =>
		createElement(QueryClientProvider, { client }, props.children)
}

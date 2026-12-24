import { queryOptions } from "@tanstack/react-query"
import { api } from "./client.ts"
import { queryKeys } from "./keys.ts"
import { shouldRetry } from "./query-policy.ts"
import type { components } from "./schema.d.ts"
import { unwrapList } from "./unwrap.ts"

export type Conversation = components["schemas"]["ConversationResponse"]
export type ConversationTurn = components["schemas"]["TurnResponse"]

export function conversationListQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.conversations.list,
		queryFn: async ({ signal }) =>
			unwrapList(await api.GET("/assistant/conversations", { signal })),
		retry: shouldRetry,
	})
}

export function conversationQueryOptions(id: string) {
	return queryOptions({
		queryKey: queryKeys.conversations.detail(id),
		queryFn: async ({ signal }) =>
			unwrapList(
				await api.GET("/assistant/conversations/{id}", { params: { path: { id } }, signal }),
			),
		staleTime: 0,
		retry: shouldRetry,
	})
}

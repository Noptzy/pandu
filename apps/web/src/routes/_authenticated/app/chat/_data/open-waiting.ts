import type { QueryClient } from "@tanstack/react-query"
import {
	assistantStore,
	claimAssistant,
	openConversation,
} from "@web/components/features/assistant"
import { conversationListQueryOptions, conversationQueryOptions } from "@web/libs/api"
import { sessionQueryOptions } from "@web/libs/auth"

function isUntouched(): boolean {
	const { turns, started, opened } = assistantStore.get()
	return turns.length === 0 && started === 0 && opened === 0
}

export async function openWaitingConversation(queryClient: QueryClient): Promise<void> {
	const owner = queryClient.getQueryData(sessionQueryOptions().queryKey)?.user.id
	if (!owner) return
	claimAssistant(owner)
	if (!isUntouched()) return
	const loadList = () => queryClient.fetchQuery(conversationListQueryOptions())
	const [latest] = await loadList()
		.catch(loadList)
		.catch(() => [])
	if (!latest?.waiting || !isUntouched()) return
	await openConversation(latest.id, owner, () =>
		queryClient.fetchQuery(conversationQueryOptions(latest.id)),
	).catch(() => undefined)
}

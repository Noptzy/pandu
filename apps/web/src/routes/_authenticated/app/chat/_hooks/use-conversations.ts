import { useQuery, useQueryClient } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	assistantSelectors,
	assistantStore,
	openConversation,
} from "@web/components/features/assistant"
import { pushToast } from "@web/components/ui"
import {
	conversationListQueryOptions,
	conversationQueryOptions,
	toUserMessage,
} from "@web/libs/api"
import { useSession } from "@web/libs/auth"
import { CHAT_COPY } from "../_constants/chat-copy.ts"
import { toConversationRows } from "../_data/chat-rows.ts"
import { chatPageActions } from "../_stores/chat-page-store.ts"

export function useConversations() {
	const queryClient = useQueryClient()
	const session = useSession()
	const list = useQuery(conversationListQueryOptions())
	const currentId = useSelector(assistantStore, assistantSelectors.conversationId)
	const owner = session.data?.user.id

	const open = async (id: string) => {
		if (!owner) return
		chatPageActions.setHistoryOpen(false)
		try {
			await openConversation(id, owner, () => queryClient.fetchQuery(conversationQueryOptions(id)))
		} catch (error) {
			pushToast({ kind: "danger", title: CHAT_COPY.openFailed, text: toUserMessage(error) })
		}
	}

	return {
		rows: toConversationRows(list.data ?? [], currentId, new Date()),
		hasFailed: list.isError && !list.data,
		retry: () => void list.refetch(),
		open,
	}
}

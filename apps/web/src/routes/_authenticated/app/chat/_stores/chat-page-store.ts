import { createStore } from "@tanstack/react-store"

export type ChatPageState = { readonly historyOpen: boolean }

export const chatPageStore = createStore<ChatPageState>({ historyOpen: false })

export const chatPageActions = {
	setHistoryOpen(historyOpen: boolean): void {
		chatPageStore.setState(() => ({ historyOpen }))
	},
}

export const selectHistoryOpen = (state: ChatPageState): boolean => state.historyOpen

import { createStore } from "@tanstack/react-store"

export const ACCOUNT_PROMPT = {
	save: "save",
	compare: "compare",
} as const

export type AccountPromptKind = (typeof ACCOUNT_PROMPT)[keyof typeof ACCOUNT_PROMPT]

export type AccountPromptState = { kind: AccountPromptKind | null }

export const accountPromptStore = createStore<AccountPromptState>({ kind: null })

export const accountPromptActions = {
	open(kind: AccountPromptKind): void {
		accountPromptStore.setState(() => ({ kind }))
	},
	close(): void {
		accountPromptStore.setState(() => ({ kind: null }))
	},
}

export const selectPromptKind = (state: AccountPromptState) => state.kind

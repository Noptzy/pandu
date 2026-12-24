import { createStore } from "@tanstack/react-store"
import type { Approval, ConversationTurn } from "@web/libs/api"
import { newTurn, storedTurn, type Turn, withApproval } from "./assistant-turns.ts"

export type AssistantState = {
	readonly owner: string | null | undefined
	readonly conversation: { readonly id: string; readonly owner: string } | null
	readonly turns: readonly Turn[]
	readonly nextId: number
	readonly started: number
	readonly opened: number
	readonly draft: string
	readonly listening: boolean
	readonly celebrating: boolean
	readonly exampleId: number | null
}

const EMPTY: AssistantState = {
	owner: undefined,
	conversation: null,
	turns: [],
	nextId: 1,
	started: 0,
	opened: 0,
	draft: "",
	listening: false,
	celebrating: false,
	exampleId: null,
}

export const assistantStore = createStore<AssistantState>(EMPTY)

function patchTurn(turnId: number, change: (turn: Turn) => Turn): void {
	assistantStore.setState((state) => ({
		...state,
		turns: state.turns.map((turn) => (turn.id === turnId ? change(turn) : turn)),
	}))
}

export const assistantActions = {
	clear(): void {
		assistantStore.setState((state) => ({
			...EMPTY,
			owner: state.owner,
			nextId: state.nextId,
			started: state.started,
			opened: state.opened,
		}))
	},
	ownerOf(): string | null | undefined {
		return assistantStore.get().owner
	},
	forgetOwner(): void {
		assistantStore.setState((state) => ({ ...EMPTY, nextId: state.nextId }))
	},
	setOwner(owner: string | null): void {
		if (assistantStore.get().owner !== owner) {
			assistantStore.setState((state) => ({ ...state, owner }))
		}
	},
	begin(question: string): number {
		const id = assistantStore.get().nextId
		assistantStore.setState((state) => ({
			...state,
			nextId: id + 1,
			started: state.started + 1,
			celebrating: false,
			turns: [...state.turns, newTurn(id, question)],
		}))
		return id
	},
	open(id: string, owner: string, stored: readonly ConversationTurn[]): void {
		assistantStore.setState((state) => ({
			...state,
			conversation: { id, owner },
			nextId: state.nextId + stored.length,
			opened: state.opened + 1,
			celebrating: false,
			turns: stored.map((turn, index) => storedTurn(state.nextId + index, turn)),
		}))
	},
	showExample(example: ConversationTurn): void {
		assistantStore.setState((state) => {
			if (state.turns.length > 0) return state
			const id = state.nextId
			return {
				...state,
				nextId: id + 1,
				opened: state.opened + 1,
				exampleId: id,
				turns: [storedTurn(id, example)],
			}
		})
	},
	hideExample(): void {
		assistantStore.setState((state) => {
			const [first, ...later] = state.turns
			if (first?.id !== state.exampleId || later.length > 0) return { ...state, exampleId: null }
			return { ...state, turns: [], exampleId: null }
		})
	},
	drop(turnId: number): void {
		assistantStore.setState((state) => ({
			...state,
			turns: state.turns.filter((turn) => turn.id !== turnId),
		}))
	},
	update: patchTurn,
	write(draft: string): void {
		assistantStore.setState((state) => ({ ...state, draft }))
	},
	listen(listening: boolean): void {
		assistantStore.setState((state) => ({ ...state, listening }))
	},
	celebrate(celebrating: boolean): void {
		assistantStore.setState((state) => ({ ...state, celebrating }))
	},
	decide(turnId: number, approval: Approval): void {
		patchTurn(turnId, (turn) => withApproval(turn, approval))
	},
	remember(id: string, owner: string | null): void {
		assistantStore.setState((state) => ({
			...state,
			conversation: owner === null ? null : { id, owner },
		}))
	},
	forgetConversation(): void {
		assistantStore.setState((state) => ({ ...state, conversation: null }))
	},
}

export function conversationFor(owner: string | null): string | null {
	const { conversation } = assistantStore.get()
	return conversation !== null && conversation.owner === owner ? conversation.id : null
}

export const assistantSelectors = {
	turns: (state: AssistantState) => state.turns,
	conversationId: (state: AssistantState) => state.conversation?.id ?? null,
	draft: (state: AssistantState) => state.draft,
	started: (state: AssistantState) => state.started,
	opened: (state: AssistantState) => state.opened,
	listening: (state: AssistantState) => state.listening,
	celebrating: (state: AssistantState) => state.celebrating,
	busy: (state: AssistantState) =>
		state.turns.some((turn) => turn.running || turn.shownWords !== null),
}

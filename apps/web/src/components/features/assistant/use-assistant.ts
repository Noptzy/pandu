import { useQueryClient } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { queryKeys } from "@web/libs/api"
import { useSession } from "@web/libs/auth"
import { useLayoutEffect } from "react"
import { MESSAGE_MAX_LENGTH } from "./assistant-copy.ts"
import { type AskInput, askAssistant, claimAssistant } from "./assistant-run.ts"
import { assistantActions, assistantSelectors, assistantStore } from "./assistant-store.ts"

export function cleanQuestion(text: string): string {
	return text.trim().slice(0, MESSAGE_MAX_LENGTH).trim()
}

export function useAssistant(profile: AskInput["profile"]) {
	const session = useSession()
	const owner = session.data?.user.id ?? null
	const settled = session.isSuccess
	const queryClient = useQueryClient()
	const turns = useSelector(assistantStore, assistantSelectors.turns)
	const busy = useSelector(assistantStore, assistantSelectors.busy)

	useLayoutEffect(() => {
		if (settled) claimAssistant(owner)
	}, [settled, owner])

	const ask = (text: string): boolean => {
		const message = cleanQuestion(text)
		if (!message) return false
		void askAssistant({
			message,
			profile,
			owner,
			onApproval: () => {
				void queryClient.invalidateQueries({ queryKey: queryKeys.approvals.all })
			},
			onSettled: () => {
				void queryClient.invalidateQueries({ queryKey: queryKeys.conversations.list })
			},
		})
		return true
	}

	const send = (text: string): boolean => (busy ? false : ask(text))

	const retry = (turnId: number, question: string): void => {
		if (busy) return
		assistantActions.drop(turnId)
		ask(question)
	}

	return { turns, busy, owner, isGuest: settled && owner === null, ask, send, retry }
}

import { useSelector } from "@tanstack/react-store"
import type { RefObject } from "react"
import type { AskInput } from "./assistant-run.ts"
import { resetAssistant } from "./assistant-run.ts"
import { assistantSelectors, assistantStore } from "./assistant-store.ts"
import { useAssistant } from "./use-assistant.ts"
import { useComposer } from "./use-composer.ts"
import { useForwardedQuestion } from "./use-forwarded-question.ts"

const hasFinePointer = () => window.matchMedia?.("(pointer: fine)").matches ?? false

export type ChatPanelOptions = {
	profile: AskInput["profile"]
	forwarded?: string
	forwardedStartsOver?: boolean
	onForwarded?: () => void
	onAsked?: () => void
	inputRef?: RefObject<HTMLTextAreaElement | null>
}

export function useChatPanel(options: ChatPanelOptions) {
	const assistant = useAssistant(options.profile)
	const started = useSelector(assistantStore, assistantSelectors.started)
	const opened = useSelector(assistantStore, assistantSelectors.opened)
	const { turns, busy } = assistant

	const send = (text: string): boolean => {
		const sent = assistant.send(text)
		if (sent) options.onAsked?.()
		return sent
	}

	const askForwarded = (text: string): boolean => {
		if (options.forwardedStartsOver) resetAssistant()
		options.onAsked?.()
		return assistant.ask(text)
	}

	useForwardedQuestion(options.forwarded, askForwarded, options.onForwarded)

	return {
		turns,
		busy,
		send,
		started,
		opened,
		retry: assistant.retry,
		isGuest: assistant.isGuest,
		isEmpty: turns.length === 0,
		lastId: turns.at(-1)?.id ?? null,
		composer: useComposer(send, busy, options.inputRef),
		focusOnOpen: options.inputRef !== undefined && turns.length === 0 && hasFinePointer(),
	}
}

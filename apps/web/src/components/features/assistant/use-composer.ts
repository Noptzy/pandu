import { useSelector } from "@tanstack/react-store"
import type { KeyboardEvent, RefObject } from "react"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import { stopAssistant } from "./assistant-run.ts"
import { assistantActions, assistantSelectors, assistantStore } from "./assistant-store.ts"

export function useComposer(
	send: (text: string) => boolean,
	busy: boolean,
	inputRef?: RefObject<HTMLTextAreaElement | null>,
) {
	const draft = useSelector(assistantStore, assistantSelectors.draft)

	const ask = () => {
		if (send(draft)) assistantActions.write("")
	}

	return {
		inputRef,
		draft,
		busy,
		write: assistantActions.write,
		submit: () => {
			if (busy) stopAssistant()
			else ask()
		},
		canPress: busy || draft.trim().length > 0,
		buttonLabel: busy ? ASSISTANT_COPY.stop : ASSISTANT_COPY.send,
		onKeyDown: (event: KeyboardEvent) => {
			if (event.key === "Escape" && busy) {
				event.stopPropagation()
				stopAssistant()
				return
			}
			if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return
			event.preventDefault()
			if (!busy) ask()
		},
		onFocus: () => assistantActions.listen(true),
		onBlur: () => assistantActions.listen(false),
	}
}

export type ComposerState = ReturnType<typeof useComposer>

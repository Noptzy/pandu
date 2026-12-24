import type { OrbState } from "@web/components/features/orb"
import type { AssistantState } from "./assistant-store.ts"

export function orbMood(state: AssistantState): OrbState {
	const last = state.turns.at(-1)
	if (last && last.shownWords !== null) return "streaming"
	if (last?.running) return last.answer ? "streaming" : "thinking"
	if (state.celebrating) return "done"
	if (last?.failure && !last.stopped) return "error"
	return state.listening ? "listening" : "idle"
}

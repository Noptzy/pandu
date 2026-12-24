import { useSelector } from "@tanstack/react-store"
import { buildSummary } from "../_data/summary-rows.ts"
import { answersOf, welcomeStore } from "../_stores/welcome-store.ts"
import { useWelcomeAreas } from "./use-welcome-areas.ts"

export function useSummaryStep() {
	const state = useSelector(welcomeStore, (current) => current)
	const areas = useWelcomeAreas()
	return buildSummary(answersOf(state), areas.data)
}

import { type MethodProfile, PROFILE_LABELS } from "@web/components/features/area"
import { useAssistant } from "@web/components/features/assistant"
import { explainQuestion } from "../_data/explain-question.ts"
import { isWide } from "../_data/map-padding.ts"
import { mapActions } from "../_stores/map-store.ts"

export function useExplainCompare(names: readonly string[], profile: MethodProfile) {
	const assistant = useAssistant(profile)

	return {
		disabled: assistant.busy || names.length === 0,
		explain: () => {
			if (!assistant.send(explainQuestion(names, PROFILE_LABELS[profile]))) return
			mapActions.setTab("asisten")
			if (!isWide(window.innerWidth)) mapActions.showDetail()
		},
	}
}

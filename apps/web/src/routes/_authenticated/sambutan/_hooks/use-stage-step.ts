import { useSelector } from "@tanstack/react-store"
import { STAGE_OPTIONS } from "../_constants/welcome-options.ts"
import { ANSWER_FIELD, STAGE } from "../_constants/welcome-values.ts"
import { answerErrorId } from "../_data/answer-error-id.ts"
import { parseStage } from "../_data/answer-parsers.ts"
import { chooseStage, welcomeStore } from "../_stores/welcome-store.ts"

export function useStageStep() {
	const stage = useSelector(welcomeStore, (state) => state.stage)
	const error = useSelector(welcomeStore, (state) => state.errors.stage)
	return {
		items: STAGE_OPTIONS,
		value: stage,
		error,
		errorId: answerErrorId(ANSWER_FIELD.stage),
		describedBy: error ? answerErrorId(ANSWER_FIELD.stage) : undefined,
		isInvalid: Boolean(error),
		showArea: stage !== null && stage !== STAGE.fresh,
		onChange: (value: string) => {
			const parsed = parseStage(value)
			if (parsed) chooseStage(parsed)
		},
	}
}

import { useSelector } from "@tanstack/react-store"
import { PROFILE_COPY } from "../_constants/profile-copy.ts"
import { FNB_OPTIONS } from "../_constants/welcome-options.ts"
import { ANSWER_FIELD } from "../_constants/welcome-values.ts"
import { answerErrorId } from "../_data/answer-error-id.ts"
import { parseFnbType } from "../_data/answer-parsers.ts"
import { profileOf } from "../_data/profile.ts"
import { chooseFnbType, welcomeStore } from "../_stores/welcome-store.ts"

export function useTypeStep() {
	const fnbType = useSelector(welcomeStore, (state) => state.fnbType)
	const error = useSelector(welcomeStore, (state) => state.errors.fnbType)
	const profile = PROFILE_COPY[profileOf(fnbType)]
	return {
		items: FNB_OPTIONS,
		value: fnbType,
		error,
		errorId: answerErrorId(ANSWER_FIELD.fnbType),
		describedBy: error ? answerErrorId(ANSWER_FIELD.fnbType) : undefined,
		isInvalid: Boolean(error),
		note:
			fnbType &&
			`Skor memakai profil ${profile.name}: pesaing dihitung dari ${profile.competitor} dalam radius 1 km`,
		onChange: (value: string) => {
			const parsed = parseFnbType(value)
			if (parsed) chooseFnbType(parsed)
		},
	}
}

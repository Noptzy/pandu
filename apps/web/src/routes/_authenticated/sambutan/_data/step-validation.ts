import { WELCOME_ERRORS } from "../_constants/welcome-copy.ts"
import {
	ANSWER_FIELD,
	type AnswerField,
	STAGE,
	WELCOME_STEP,
	type WelcomeAnswers,
} from "../_constants/welcome-values.ts"

export type StepCheck =
	| { ok: true }
	| {
			ok: false
			field: AnswerField
			message: string
			toast: { title: string; text: string }
	  }

function failure(field: "stage" | "areaId" | "fnbType"): StepCheck {
	const copy = WELCOME_ERRORS[field]
	return { ok: false, field, message: copy.inline, toast: { title: copy.title, text: copy.text } }
}

function checkStage(answers: WelcomeAnswers): StepCheck {
	if (answers.stage === null) return failure(ANSWER_FIELD.stage)
	if (answers.stage !== STAGE.fresh && answers.areaId === null) return failure(ANSWER_FIELD.areaId)
	return { ok: true }
}

function checkType(answers: WelcomeAnswers): StepCheck {
	return answers.fnbType === null ? failure(ANSWER_FIELD.fnbType) : { ok: true }
}

export function checkStep(step: number, answers: WelcomeAnswers): StepCheck {
	if (step === WELCOME_STEP.stage) return checkStage(answers)
	if (step === WELCOME_STEP.type) return checkType(answers)
	return { ok: true }
}

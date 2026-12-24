import { WELCOME_STEPS } from "../_constants/welcome-copy.ts"

export type StepDefinition = (typeof WELCOME_STEPS)[number]

export function stepDefinition(step: number): StepDefinition {
	return WELCOME_STEPS[Math.min(Math.max(step, 0), WELCOME_STEPS.length - 1)] ?? WELCOME_STEPS[0]
}

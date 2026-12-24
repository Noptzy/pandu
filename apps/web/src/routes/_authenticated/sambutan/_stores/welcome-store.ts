import { createStore } from "@tanstack/react-store"
import {
	type AnswerField,
	type Customer,
	EMPTY_ANSWERS,
	type FnbType,
	type PriceRange,
	STAGE,
	type Stage,
	WELCOME_STEP,
	type WelcomeAnswers,
} from "../_constants/welcome-values.ts"

export type WelcomeErrors = Readonly<Partial<Record<AnswerField, string>>>

export type WelcomeState = WelcomeAnswers & {
	ownerId: string | null
	step: number
	wentBack: boolean
	errors: WelcomeErrors
	notice: string | null
	submitting: boolean
}

const INITIAL: WelcomeState = {
	...EMPTY_ANSWERS,
	ownerId: null,
	step: WELCOME_STEP.stage,
	wentBack: false,
	errors: {},
	notice: null,
	submitting: false,
}

export const welcomeStore = createStore<WelcomeState>(INITIAL)

function without(errors: WelcomeErrors, ...fields: AnswerField[]): WelcomeErrors {
	return Object.fromEntries(
		Object.entries(errors).filter(([key]) => !fields.some((f) => f === key)),
	)
}

export function resetWelcome(): void {
	welcomeStore.setState(() => INITIAL)
}

export function enterWelcome(userId: string | null): void {
	welcomeStore.setState((state) =>
		userId !== null && state.ownerId === userId
			? { ...state, errors: {}, notice: null, submitting: false }
			: { ...INITIAL, ownerId: userId },
	)
}

export function patchWelcome(patch: Partial<WelcomeState>): void {
	welcomeStore.setState((state) => ({ ...state, ...patch }))
}

export function chooseStage(stage: Stage): void {
	welcomeStore.setState((state) => ({
		...state,
		stage,
		areaId: stage === STAGE.fresh ? null : state.areaId,
		errors: without(state.errors, "stage", ...(stage === STAGE.fresh ? (["areaId"] as const) : [])),
		notice: null,
	}))
}

export function chooseArea(areaId: number): void {
	welcomeStore.setState((state) => ({
		...state,
		areaId,
		errors: without(state.errors, "areaId"),
		notice: null,
	}))
}

export function chooseFnbType(fnbType: FnbType): void {
	welcomeStore.setState((state) => ({
		...state,
		fnbType,
		errors: without(state.errors, "fnbType"),
		notice: null,
	}))
}

export function chooseCustomers(customers: readonly Customer[]): void {
	welcomeStore.setState((state) => ({
		...state,
		customers,
		errors: without(state.errors, "customers"),
		notice: null,
	}))
}

export function choosePriceRange(priceRange: PriceRange): void {
	welcomeStore.setState((state) => ({
		...state,
		priceRange,
		errors: without(state.errors, "priceRange"),
		notice: null,
	}))
}

export function answersOf(state: WelcomeState): WelcomeAnswers {
	return {
		stage: state.stage,
		areaId: state.areaId,
		fnbType: state.fnbType,
		customers: state.customers,
		priceRange: state.priceRange,
	}
}

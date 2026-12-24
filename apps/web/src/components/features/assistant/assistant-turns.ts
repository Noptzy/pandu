import type { Approval, ConversationTurn } from "@web/libs/api"
import type { EventStreamOutcome } from "@web/libs/event-stream"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import { type AssistantEvent, type AssistantMapEffect, mapEffect } from "./assistant-events.ts"

export type StepState = "todo" | "doing" | "done" | "failed"

export type TurnStep = {
	readonly id: string
	readonly title: string
	readonly state: StepState
	readonly detail: string
}

export type ProductionRow = ConversationTurn["production"][number]

export type GuestChoice = "waiting" | "save" | "skip"

export type Turn = {
	readonly id: number
	readonly question: string
	readonly steps: readonly TurnStep[]
	readonly map: AssistantMapEffect | null
	readonly production: readonly ProductionRow[]
	readonly approvals: readonly Approval[]
	readonly signIn: { readonly title: string; readonly description: string } | null
	readonly answer: { readonly text: string; readonly mode: "model" | "local" } | null
	readonly failure: string | null
	readonly stopped: boolean
	readonly shownWords: number | null
	readonly stepsOpen: boolean
	readonly pickedArea: number | null
	readonly guestChoice: GuestChoice
	readonly running: boolean
}

export function newTurn(id: number, question: string): Turn {
	return {
		id,
		question,
		steps: [],
		map: null,
		production: [],
		approvals: [],
		signIn: null,
		answer: null,
		failure: null,
		stopped: false,
		shownWords: null,
		stepsOpen: false,
		pickedArea: null,
		guestChoice: "waiting",
		running: true,
	}
}

export function storedTurn(id: number, stored: ConversationTurn): Turn {
	return {
		...newTurn(id, stored.question),
		steps: stored.steps.map((step, index) => ({
			id: `${stored.id}-${index}`,
			title: step.title,
			state: step.status === "done" ? "done" : "failed",
			detail: step.detail,
		})),
		map: stored.map ? mapEffect.parse(stored.map) : null,
		production: stored.production,
		approvals: stored.approvals,
		answer: { text: stored.answer, mode: stored.mode === "model" ? "model" : "local" },
		running: false,
	}
}

function pointsAtAreas(effect: AssistantMapEffect): boolean {
	return effect.select !== null || effect.compare.length > 0
}

function laterMap(
	next: AssistantMapEffect | null,
	earlier: AssistantMapEffect | null,
): AssistantMapEffect | null {
	if (!next) return earlier
	return earlier && pointsAtAreas(earlier) && !pointsAtAreas(next) ? earlier : next
}

export function withApproval(turn: Turn, approval: Approval): Turn {
	const known = turn.approvals.some((item) => item.id === approval.id)
	const approvals = known
		? turn.approvals.map((item) => (item.id === approval.id ? approval : item))
		: [...turn.approvals, approval]
	return { ...turn, approvals }
}

export function applyEvent(turn: Turn, event: AssistantEvent): Turn {
	switch (event.type) {
		case "plan":
			return {
				...turn,
				steps: event.steps.map((step) => ({
					state: "todo",
					detail: "",
					...turn.steps.find((known) => known.id === step.id),
					...step,
				})),
			}
		case "step":
			return {
				...turn,
				map: laterMap(event.map, turn.map),
				steps: turn.steps.map((step) =>
					step.id === event.id
						? {
								...step,
								state: event.status === "running" ? "doing" : event.status,
								detail: event.detail || step.detail,
							}
						: step,
				),
			}
		case "production":
			return { ...turn, production: event.rows }
		case "approval":
			return withApproval(turn, event.approval)
		case "signin":
			return { ...turn, signIn: { title: event.title, description: event.description } }
		case "answer":
			return { ...turn, answer: { text: event.text, mode: event.mode } }
		case "error":
			return { ...turn, failure: ASSISTANT_COPY.unreachable }
		default:
			return turn
	}
}

function failureOf(turn: Turn, outcome: EventStreamOutcome): string | null {
	if (turn.answer) return null
	if (turn.failure) return turn.failure
	if (outcome.status === "error") return outcome.message
	return outcome.status === "aborted" ? ASSISTANT_COPY.stopped : ASSISTANT_COPY.unreachable
}

export function settleTurn(turn: Turn, outcome: EventStreamOutcome): Turn {
	const failure = failureOf(turn, outcome)
	const steps = turn.steps.map((step) =>
		step.state === "doing" ? { ...step, state: "failed" as const } : step,
	)
	return { ...turn, steps, failure, stopped: outcome.status === "aborted", running: false }
}

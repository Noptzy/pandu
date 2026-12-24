import type { ConversationTurn } from "@web/libs/api"
import { buildUrl } from "@web/libs/api/build-url.ts"
import { type EventStreamOutcome, runEventStream } from "@web/libs/event-stream"
import { finishReveal, startReveal } from "./answer-reveal.ts"
import {
	type AssistantEvent,
	type AssistantMapEffect,
	parseAssistantEvent,
} from "./assistant-events.ts"
import { assistantActions, assistantStore, conversationFor } from "./assistant-store.ts"
import { applyEvent, settleTurn } from "./assistant-turns.ts"

export const ASSISTANT_PATH = "/assistant/messages"

export type AskInput = {
	readonly message: string
	readonly profile: "kopi" | "makan" | null
	readonly owner: string | null
	readonly onApproval?: () => void
	readonly onSettled?: () => void
}

type MapListener = (effect: AssistantMapEffect) => void

const mapListeners = new Set<MapListener>()
let active: { controller: AbortController; turnId: number } | null = null

export function onAssistantMap(listener: MapListener): () => void {
	mapListeners.add(listener)
	return () => {
		mapListeners.delete(listener)
	}
}

export function showOnMap(effect: AssistantMapEffect): void {
	for (const listener of mapListeners) listener(effect)
}

export function stopAssistant(): void {
	finishReveal()
	if (!active) return
	const { controller, turnId } = active
	active = null
	controller.abort()
	assistantActions.update(turnId, (turn) => settleTurn(turn, { status: "aborted" }))
}

export async function openConversation(
	id: string,
	owner: string,
	load: () => Promise<readonly ConversationTurn[]>,
): Promise<void> {
	const before = assistantStore.get()
	const stored = await load()
	const now = assistantStore.get()
	const moved = now.started !== before.started || now.opened !== before.opened
	if (moved || now.owner !== owner) return
	stopAssistant()
	assistantActions.open(id, owner, stored)
}

export function resetAssistant(): void {
	stopAssistant()
	assistantActions.clear()
}

export function claimAssistant(owner: string | null): void {
	const previous = assistantActions.ownerOf()
	if (typeof previous === "string" && previous !== owner) {
		stopAssistant()
		assistantActions.forgetOwner()
	}
	assistantActions.setOwner(owner)
}

function receive(turnId: number, input: AskInput, event: AssistantEvent): void {
	if (event.type === "conversation") {
		assistantActions.remember(event.conversationId, input.owner)
		return
	}
	assistantActions.update(turnId, (turn) => applyEvent(turn, event))
	if (event.type === "answer") startReveal(turnId, event.text)
	if (event.type === "approval") input.onApproval?.()
	if (event.type === "step" && event.map) showOnMap(event.map)
}

export async function askAssistant(input: AskInput): Promise<EventStreamOutcome> {
	stopAssistant()
	const controller = new AbortController()
	const conversationId = conversationFor(input.owner)
	const turnId = assistantActions.begin(input.message)
	active = { controller, turnId }
	const outcome = await runEventStream<AssistantEvent>({
		request: {
			url: buildUrl(ASSISTANT_PATH),
			body: { message: input.message, profile: input.profile, conversationId },
		},
		signal: controller.signal,
		parse: parseAssistantEvent,
		onEvent: (event) => receive(turnId, input, event),
	})
	input.onSettled?.()
	if (active?.turnId !== turnId) return outcome
	active = null
	if (outcome.status === "error" && conversationId !== null) assistantActions.forgetConversation()
	assistantActions.update(turnId, (turn) => settleTurn(turn, outcome))
	return outcome
}

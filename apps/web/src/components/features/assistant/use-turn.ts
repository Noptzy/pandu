import type { Approval } from "@web/libs/api"
import { modeOf } from "./answer-profile.ts"
import { plainAnswer, toParagraphs } from "./answer-text.ts"
import type { AssistantMapEffect } from "./assistant-events.ts"
import { assistantActions } from "./assistant-store.ts"
import type { Turn } from "./assistant-turns.ts"
import type { ChatSettings } from "./chat-context.ts"
import { toProductionRows } from "./production-rows.ts"
import { areasOf, kindOf } from "./turn-kind.ts"
import { toWorkView } from "./work-view.ts"

function latestOf(approvals: readonly Approval[], known: readonly Approval[]): readonly Approval[] {
	return approvals.map((approval) => {
		const decided = known.find((item) => item.id === approval.id)
		return approval.status === "pending" && decided ? decided : approval
	})
}

function pickedOn(map: AssistantMapEffect, picked: number | null): AssistantMapEffect {
	if (picked !== null) return { ...map, select: picked, compare: [] }
	return map.compare.length > 1 ? { ...map, select: null } : map
}

export function useTurn(turn: Turn, settings: ChatSettings) {
	const kind = kindOf(turn)
	const isWhole = turn.answer !== null && turn.shownWords === null
	const areaIds = areasOf(turn)
	const embedsMap = settings.variant === "page"
	const { map } = turn

	return {
		work: toWorkView(turn),
		toggleWork: () =>
			assistantActions.update(turn.id, (item) => ({ ...item, stepsOpen: !item.stepsOpen })),
		paragraphs: turn.answer ? toParagraphs(turn.answer.text, turn.shownWords) : [],
		plainText: plainAnswer(turn.answer?.text ?? ""),
		mode: modeOf(map),
		areaIds,
		map: (isWhole && embedsMap && map) || null,
		hasTable: isWhole && areaIds.length > 1,
		production: toProductionRows(isWhole ? turn.production.filter((row) => row.quantity > 0) : []),
		approvals: isWhole ? latestOf(turn.approvals, settings.known) : [],
		signIn: isWhole ? turn.signIn : null,
		offersSave: isWhole && settings.isGuest && kind === "compare",
		hasTools: isWhole && kind !== "unknown" && settings.variant !== "plain",
		hasLetters: settings.variant !== "plain",
		showsMapLink: settings.variant === "narrow" && map !== null,
		openMap: () => {
			if (map) settings.onOpenMap(pickedOn(map, turn.pickedArea))
		},
		pick: (pickedArea: number) =>
			assistantActions.update(turn.id, (item) => ({ ...item, pickedArea })),
		decide: (approval: Approval) => {
			assistantActions.decide(turn.id, approval)
		},
	}
}

import type { Approval, Conversation } from "@web/libs/api"
import { CHAT_COPY, DECIDED_LIMIT } from "../_constants/chat-copy.ts"
import { conversationMoment, decidedMoment } from "./moment-text.ts"

export type ConversationRow = {
	readonly id: string
	readonly title: string
	readonly detail: string
	readonly isWaiting: boolean
	readonly isCurrent: boolean
}

export type DecidedRow = {
	readonly id: string
	readonly title: string
	readonly detail: string
}

function decidedAtOf(approval: Approval): string {
	return approval.decidedAt ?? approval.requestedAt
}

function verdictOf(approval: Approval): string {
	return approval.status === "approved" ? CHAT_COPY.approved : CHAT_COPY.rejected
}

export function toConversationRows(
	conversations: readonly Conversation[],
	currentId: string | null,
	now: Date,
): readonly ConversationRow[] {
	return conversations.map((conversation) => ({
		id: conversation.id,
		title: conversation.title,
		detail: conversation.waiting
			? CHAT_COPY.waiting
			: conversationMoment(conversation.updatedAt, now),
		isWaiting: conversation.waiting,
		isCurrent: conversation.id === currentId,
	}))
}

export function toDecidedRows(approvals: readonly Approval[], now: Date): readonly DecidedRow[] {
	return approvals
		.filter((approval) => approval.status !== "pending")
		.sort((a, b) => decidedAtOf(b).localeCompare(decidedAtOf(a)))
		.slice(0, DECIDED_LIMIT)
		.map((approval) => ({
			id: approval.id,
			title: approval.title,
			detail: [verdictOf(approval), decidedMoment(decidedAtOf(approval), now)]
				.filter(Boolean)
				.join(", "),
		}))
}

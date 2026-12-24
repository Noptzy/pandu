import type { Approval } from "@web/libs/api"
import type { AssistantMapEffect } from "./assistant-events.ts"

export type ChatVariant = "page" | "narrow" | "plain"

export type OpenMap = (effect: AssistantMapEffect) => void

export type ChatSettings = {
	readonly variant: ChatVariant
	readonly isGuest: boolean
	readonly known: readonly Approval[]
	readonly onOpenMap: OpenMap
}

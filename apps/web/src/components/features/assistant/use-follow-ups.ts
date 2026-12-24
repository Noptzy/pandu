import { useQuery } from "@tanstack/react-query"
import { areaCompareQueryOptions, areaListQueryOptions } from "@web/libs/api"
import { MODE_PROFILE, modeOf } from "./answer-profile.ts"
import type { Turn } from "./assistant-turns.ts"
import type { ChatSettings } from "./chat-context.ts"
import { toFollowUps } from "./follow-ups.ts"
import { areasOf, kindOf } from "./turn-kind.ts"

type FollowUpSettings = Pick<ChatSettings, "isGuest" | "variant">

const NONE: readonly string[] = []

export function useFollowUps(turn: Turn, settings: FollowUpSettings): readonly string[] {
	const profile = MODE_PROFILE[modeOf(turn.map)]
	const areas = useQuery({ ...areaListQueryOptions(profile), enabled: turn.map !== null })
	const comparison = useQuery({
		...areaCompareQueryOptions(areasOf(turn), profile),
		enabled: kindOf(turn) === "compare",
	})
	if (settings.variant === "plain") return NONE
	return toFollowUps({
		turn,
		areas: areas.data ?? [],
		comparison: comparison.data ?? null,
		isGuest: settings.isGuest,
	})
}

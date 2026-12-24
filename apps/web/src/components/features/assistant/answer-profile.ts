import { AREA_PROFILE, type AreaProfile } from "@web/libs/api"
import type { AssistantMapEffect } from "./assistant-events.ts"

export type AnswerMode = NonNullable<AssistantMapEffect["mode"]>

export const MODE_PROFILE: Record<AnswerMode, AreaProfile> = {
	kopi: AREA_PROFILE.coffee,
	makan: AREA_PROFILE.eatery,
	sebaran: AREA_PROFILE.coffee,
}

export const MODE_BUSINESS: Record<AnswerMode, string> = {
	kopi: "kedai kopi",
	makan: "warung makan",
	sebaran: "kedai kopi",
}

export const MODE_RIVAL: Record<AnswerMode, string> = {
	kopi: "kafe",
	makan: "restoran",
	sebaran: "tempat makan",
}

export function modeOf(map: AssistantMapEffect | null): AnswerMode {
	return map?.mode ?? "kopi"
}

import {
	AREA_PROFILE,
	type AreaProfile,
	type AreaSummary,
	type BusinessProfile,
} from "@web/libs/api"
import { FNB_OPTIONS } from "@web/routes/_authenticated/sambutan/_constants/welcome-options.ts"
import { STAGE } from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"

export type FocusArea = { area: AreaSummary; isOwn: boolean }

export const PROFILE_WORDS = {
	[AREA_PROFILE.coffee]: { business: "kedai kopi", places: "kafe", count: "cafe", icon: "cup" },
	[AREA_PROFILE.eatery]: {
		business: "warung makan",
		places: "restoran",
		count: "restaurant",
		icon: "bowl",
	},
} as const

export function profileFor(fnbType: string | null | undefined): AreaProfile {
	return FNB_OPTIONS.find((option) => option.value === fnbType)?.profile ?? AREA_PROFILE.coffee
}

export function byRank(areas: readonly AreaSummary[]): AreaSummary[] {
	return [...areas].sort((first, second) => first.rank - second.rank)
}

export function focusArea(
	areas: readonly AreaSummary[],
	business: BusinessProfile,
): FocusArea | null {
	const own =
		business.stage === STAGE.fresh ? undefined : areas.find((area) => area.id === business.areaId)
	if (own) return { area: own, isOwn: true }
	const [best] = byRank(areas)
	return best ? { area: best, isOwn: false } : null
}

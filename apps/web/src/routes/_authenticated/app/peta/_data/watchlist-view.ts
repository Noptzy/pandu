import { classOfRank } from "@web/components/features/map"
import type { ScoreRamp } from "@web/components/ui"
import type { WatchlistItem, WatchlistProfile } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { lowerFirst } from "@web/utils/text-case.ts"
import { WATCHLIST_COPY } from "../_constants/dashboard-copy.ts"
import { profileTitle } from "./detail-view.ts"

export type WatchlistRow = {
	readonly id: string
	readonly areaId: number
	readonly areaName: string
	readonly profile: WatchlistProfile
	readonly meta: string
	readonly score: string
	readonly ramp: ScoreRamp
	readonly removeLabel: string
}

export function toWatchlistRows(items: readonly WatchlistItem[]): readonly WatchlistRow[] {
	return items.map((item) => ({
		id: item.id,
		areaId: item.areaId,
		areaName: item.areaName,
		profile: item.profile,
		meta: [profileTitle(item.profile), lowerFirst(item.note?.trim() ?? "")]
			.filter(Boolean)
			.join(", "),
		score: formatWhole(item.score),
		ramp: classOfRank(item.rank),
		removeLabel: `${WATCHLIST_COPY.remove} ${item.areaName} ${WATCHLIST_COPY.removeSuffix}`,
	}))
}

export function isSaved(
	items: readonly WatchlistItem[],
	areaId: number,
	profile: WatchlistProfile,
): boolean {
	return items.some((item) => item.areaId === areaId && item.profile === profile)
}

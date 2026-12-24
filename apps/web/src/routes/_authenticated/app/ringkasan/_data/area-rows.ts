import { classOfRank } from "@web/components/features/map"
import type { ScoreRamp } from "@web/components/ui"
import type { AreaProfile, AreaSummary, WatchlistItem } from "@web/libs/api"
import { profileTitle } from "@web/routes/_authenticated/app/peta/_data/detail-view.ts"
import type { DashboardSearch } from "@web/routes/_authenticated/app/peta/_schema/dashboard-search.ts"
import { formatWhole } from "@web/utils/number-format.ts"
import { lowerFirst } from "@web/utils/text-case.ts"
import { AREA_ROWS, SUMMARY_COPY } from "../_constants/summary-copy.ts"
import { PROFILE_WORDS } from "./focus-area.ts"

export type AreaRow = {
	readonly key: string
	readonly title: string
	readonly detail: string
	readonly score: string
	readonly ramp: ScoreRamp
	readonly isOwn: boolean
	readonly search: DashboardSearch
}

const MODES: Record<AreaProfile, DashboardSearch["mode"]> = { coffee: "kopi", eatery: "makan" }

export function ownAreaRow(area: AreaSummary, total: number, profile: AreaProfile): AreaRow {
	const words = PROFILE_WORDS[profile]
	return {
		key: "own",
		title: `${area.name}, lokasimu sekarang`,
		detail: `Peringkat ${area.rank} dari ${total}, ada ${formatWhole(area.counts[words.count])} ${words.places}`,
		score: formatWhole(area.score),
		ramp: classOfRank(area.rank),
		isOwn: true,
		search: { area: area.id, mode: MODES[profile] },
	}
}

export function watchlistRows(items: readonly WatchlistItem[]): readonly AreaRow[] {
	return items.slice(0, AREA_ROWS).map((item) => ({
		key: item.id,
		title: item.areaName,
		detail: [profileTitle(item.profile), lowerFirst(item.note?.trim() ?? "")]
			.filter(Boolean)
			.join(", "),
		score: formatWhole(item.score),
		ramp: classOfRank(item.rank),
		isOwn: false,
		search: { area: item.areaId, mode: item.profile },
	}))
}

export function areasTitle(count: number, hasOwn: boolean): string {
	if (count === 0) return hasOwn ? SUMMARY_COPY.ownArea : SUMMARY_COPY.areas
	return hasOwn ? `Lokasimu dan ${count} area incaran` : `${count} area incaran`
}

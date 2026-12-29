import { keepPreviousData, useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { topAreas } from "@web/components/features/area-shapes/shape-view.ts"
import {
	AREA_PROFILE,
	type AreaProfile,
	areaDetailQueryOptions,
	areaListQueryOptions,
} from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { landingActions, landingStore } from "./landing-store.ts"
import { firstAreaId, toScoreStrip, waitingStrip } from "./score-strip-view.ts"

const PROFILE_ITEMS = [
	{ id: "kopi", label: "Kedai kopi" },
	{ id: "makan", label: "Warung makan" },
] as const

const AREA_PROFILES: Record<(typeof PROFILE_ITEMS)[number]["id"], AreaProfile> = {
	kopi: AREA_PROFILE.coffee,
	makan: AREA_PROFILE.eatery,
}

export function useHero() {
	const mode = useSelector(landingStore, (state) => state.profile)
	const picked = useSelector(landingStore, (state) => state.areaId)
	const profile = AREA_PROFILES[mode]
	const areas = useQuery(areaListQueryOptions(profile))
	const areaId = picked ?? firstAreaId(areas.data ?? [])
	const detail = useQuery({
		...areaDetailQueryOptions(areaId ?? 0, profile),
		enabled: areaId !== null,
		placeholderData: keepPreviousData,
	})

	return {
		mode,
		profiles: PROFILE_ITEMS,
		setProfile: landingActions.setProfile,
		areaId,
		pickArea: landingActions.pickArea,
		top: topAreas(areas.data ?? [], 3, mode).map((area) => ({
			id: area.id,
			name: area.name,
			score: formatWhole(area.score),
		})),
		strip: detail.data
			? toScoreStrip(detail.data, areas.data?.length ?? 0)
			: waitingStrip(areas.isError || detail.isError),
	}
}

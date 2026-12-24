import { useQuery } from "@tanstack/react-query"
import { topAreas } from "@web/components/features/area-shapes"
import { AREA_PROFILE, type AreaSummary, areaListQueryOptions } from "@web/libs/api"

export const ART_TOP_COUNT = 3

const topThree = (areas: readonly AreaSummary[]) => topAreas(areas, ART_TOP_COUNT)

export function useScoreArt(): { top: readonly AreaSummary[] } {
	const top = useQuery({ ...areaListQueryOptions(AREA_PROFILE.coffee), select: topThree }).data
	return { top: top ?? [] }
}

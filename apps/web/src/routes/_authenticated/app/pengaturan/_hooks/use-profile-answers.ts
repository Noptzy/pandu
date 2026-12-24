import { useQuery } from "@tanstack/react-query"
import { areaListQueryOptions, type BusinessProfile } from "@web/libs/api"
import { WELCOME_RETAKE_SEARCH } from "@web/libs/auth"
import { parseFnbType } from "@web/routes/_authenticated/sambutan/_data/answer-parsers.ts"
import { profileOf } from "@web/routes/_authenticated/sambutan/_data/profile.ts"
import { resetWelcome } from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { AREA_COPY } from "../_constants/settings-copy.ts"
import { profileRows } from "../_data/profile-rows.ts"

function useAreaName(business: BusinessProfile): string {
	const areaId = business.areaId ?? null
	const profile = profileOf(parseFnbType(business.fnbType ?? ""))
	const areas = useQuery({ ...areaListQueryOptions(profile), enabled: areaId !== null })
	if (areaId === null) return AREA_COPY.none
	const name = areas.data?.find((area) => area.id === areaId)?.name
	return name ?? (areas.isPending ? AREA_COPY.loading : AREA_COPY.failed)
}

export function useProfileAnswers(business: BusinessProfile) {
	return {
		rows: profileRows(business, useAreaName(business)),
		retakeSearch: WELCOME_RETAKE_SEARCH,
		restartWelcome: resetWelcome,
	}
}

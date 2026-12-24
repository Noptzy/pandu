import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { AREA_PROFILE, areaListQueryOptions } from "@web/libs/api"
import { STAGE_COPY } from "../_constants/welcome-copy.ts"
import { toDistrictItems } from "../_data/district-items.ts"
import { chooseArea, welcomeStore } from "../_stores/welcome-store.ts"

export function useDistrictField() {
	const query = useQuery({ ...areaListQueryOptions(AREA_PROFILE.coffee), select: toDistrictItems })
	const areaId = useSelector(welcomeStore, (state) => state.areaId)
	const storedError = useSelector(welcomeStore, (state) => state.errors.areaId)
	const isFailed = query.isError
	return {
		items: query.data ?? [],
		value: areaId === null ? null : String(areaId),
		error: storedError,
		isFailed,
		isDisabled: query.isPending || isFailed,
		placeholder: query.isPending ? STAGE_COPY.areaLoading : STAGE_COPY.areaPlaceholder,
		onChange: (id: string) => chooseArea(Number(id)),
		retry: () => {
			void query.refetch()
		},
	}
}

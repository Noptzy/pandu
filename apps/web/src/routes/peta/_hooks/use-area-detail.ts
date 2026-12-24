import { useQuery } from "@tanstack/react-query"
import {
	AREA_CARD_COPY,
	CARD_STATE,
	toCardProblem,
	toCardState,
} from "@web/components/features/area"
import { areaDetailQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useAreaDetail(areaId: number) {
	const { profile } = usePetaView()
	const query = useQuery(areaDetailQueryOptions(areaId, PROFILE_AREA[profile]))
	const state = toCardState(query)
	const retry = () => {
		void query.refetch()
	}

	return {
		profile,
		isLoading: state === CARD_STATE.loading,
		detail: query.data ?? null,
		problem:
			state === CARD_STATE.error
				? toCardProblem({
						error: query.error,
						missing: AREA_CARD_COPY.missing,
						title: AREA_CARD_COPY.problemTitle,
						retryLabel: AREA_CARD_COPY.retry,
						retry,
					})
				: null,
	}
}

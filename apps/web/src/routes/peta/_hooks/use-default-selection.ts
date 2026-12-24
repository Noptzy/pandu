import { useSuspenseQuery } from "@tanstack/react-query"
import { getRouteApi } from "@tanstack/react-router"
import { areaListQueryOptions } from "@web/libs/api"
import { useEffect, useRef } from "react"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { isWide } from "../_data/map-padding.ts"
import { buildRankingRows } from "../_data/ranking-rows.ts"
import { mapActions } from "../_stores/map-store.ts"
import { usePetaView } from "./use-peta-view.ts"

const petaRoute = getRouteApi("/peta/")

export function useDefaultSelection(): void {
	const navigate = petaRoute.useNavigate()
	const { mode, areaId, profile } = usePetaView()
	const summaries = useSuspenseQuery(areaListQueryOptions(PROFILE_AREA[profile])).data
	const decided = useRef(false)

	useEffect(() => {
		if (decided.current) return
		decided.current = true
		if (areaId !== null || !isWide(window.innerWidth)) return
		const top = buildRankingRows(summaries, mode)[0]
		if (!top) return
		mapActions.setQuietArea(top.id)
		void navigate({ search: (previous) => ({ ...previous, area: top.id }), replace: true })
	}, [areaId, summaries, mode, navigate])
}

import { useSuspenseQuery } from "@tanstack/react-query"
import { getRouteApi } from "@tanstack/react-router"
import {
	type AssistantMapEffect,
	assistantActions,
	mapSuggestions,
	showOnMap,
} from "@web/components/features/assistant"
import { AREA_PROFILE, areaListQueryOptions } from "@web/libs/api"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { isWide } from "../_data/map-padding.ts"
import { mapActions } from "../_stores/map-store.ts"
import { usePetaView } from "./use-peta-view.ts"

const petaRoute = getRouteApi("/peta/")

export function useAssistantPanel() {
	const navigate = petaRoute.useNavigate()
	const forwarded = petaRoute.useSearch().tanya
	const { profile } = usePetaView()
	const coffee = useSuspenseQuery(areaListQueryOptions(AREA_PROFILE.coffee)).data

	return {
		profile,
		forwarded,
		clearForwarded: () => {
			void navigate({
				search: (previous) => ({ ...previous, tanya: undefined }),
				replace: true,
			})
		},
		onAsked: () => {
			assistantActions.hideExample()
			if (!isWide(window.innerWidth)) mapActions.expandList()
		},
		openMap: (effect: AssistantMapEffect) => {
			mapActions.collapseList()
			showOnMap(effect)
		},
		title: PETA_COPY.assistantTitle,
		body: PETA_COPY.assistantBody,
		placeholder: PETA_COPY.assistantPlaceholder,
		suggestions: mapSuggestions(coffee.find((area) => area.rank === 1)?.name ?? null),
	}
}

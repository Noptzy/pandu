import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { areaDetailQueryOptions } from "@web/libs/api"
import { STAGE } from "../_constants/welcome-values.ts"
import { buildPreview, type PreviewView } from "../_data/preview-view.ts"
import { profileOf } from "../_data/profile.ts"
import { answersOf, welcomeStore } from "../_stores/welcome-store.ts"
import { useWelcomeAreas } from "./use-welcome-areas.ts"

export function useWelcomePreview(): PreviewView {
	const state = useSelector(welcomeStore, (current) => current)
	const areas = useWelcomeAreas()
	const hasArea = state.stage !== null && state.stage !== STAGE.fresh && state.areaId !== null
	const detail = useQuery({
		...areaDetailQueryOptions(state.areaId ?? 0, profileOf(state.fnbType)),
		enabled: hasArea,
	})
	return buildPreview({
		answers: answersOf(state),
		areas: areas.data,
		detail: hasArea ? detail.data : undefined,
	})
}

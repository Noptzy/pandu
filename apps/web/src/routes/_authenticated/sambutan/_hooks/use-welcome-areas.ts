import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { areaListQueryOptions } from "@web/libs/api"
import { profileOf } from "../_data/profile.ts"
import { welcomeStore } from "../_stores/welcome-store.ts"

export function useWelcomeAreas() {
	const fnbType = useSelector(welcomeStore, (state) => state.fnbType)
	return useQuery(areaListQueryOptions(profileOf(fnbType)))
}

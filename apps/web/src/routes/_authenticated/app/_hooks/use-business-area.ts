import { useQuery } from "@tanstack/react-query"
import { areaListQueryOptions } from "@web/libs/api"
import { businessQueryOptions } from "@web/libs/auth"
import { profileFor } from "../ringkasan/_data/focus-area.ts"

export function useBusinessArea() {
	const business = useQuery(businessQueryOptions())
	const profile = profileFor(business.data?.fnbType)
	const areas = useQuery({ ...areaListQueryOptions(profile), enabled: business.isSuccess })
	const area = areas.data?.find((item) => item.id === business.data?.areaId) ?? null
	return { business, areas, profile, area }
}

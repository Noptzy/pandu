import { useQuery } from "@tanstack/react-query"
import { businessQueryOptions } from "@web/libs/auth"

export function useProfileCard() {
	const business = useQuery(businessQueryOptions())
	return {
		business: business.data ?? null,
		isLoading: business.isPending,
		isFailed: business.isError && !business.data,
		isRetrying: business.isFetching,
		retry: () => {
			void business.refetch()
		},
	}
}

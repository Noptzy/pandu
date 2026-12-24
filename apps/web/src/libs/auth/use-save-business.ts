import { useMutation, useQueryClient } from "@tanstack/react-query"
import type { BusinessPayload } from "@web/libs/api"
import { api, unwrap } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { markOnboarded } from "./mark-onboarded.ts"

export function useSaveBusiness() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.saveBusiness,
		mutationFn: async (input: BusinessPayload) => unwrap(await api.PUT("/business", input)),
		onSuccess: (business) => {
			queryClient.setQueryData(authKeys.business, business)
			markOnboarded(queryClient, business)
			return queryClient.invalidateQueries({ queryKey: authKeys.session })
		},
	})
}

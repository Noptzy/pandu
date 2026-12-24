import { useMutation, useQueryClient } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import type { DeleteBusinessPayload } from "@web/libs/api"
import { api } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { endSession } from "./session-state.ts"

export const BUSINESS_DELETED_TOAST = {
	kind: "success",
	title: "Usaha dan akunmu sudah dihapus",
} as const

export function useDeleteBusiness() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.deleteBusiness,
		mutationFn: async (input: DeleteBusinessPayload) => {
			const { error } = await api.DELETE("/business", input)
			if (error) throw error
		},
		onSuccess: () => {
			endSession(queryClient)
			pushToast(BUSINESS_DELETED_TOAST)
		},
	})
}

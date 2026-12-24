import { useMutation, useQueryClient } from "@tanstack/react-query"
import type { ResetPasswordPayload } from "@web/libs/api"
import { api } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { SECRET_MUTATION_GC_MS } from "./mutation-policy.ts"
import { endSession } from "./session-state.ts"

export function useResetPassword() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.resetPassword,
		gcTime: SECRET_MUTATION_GC_MS,
		mutationFn: async (input: ResetPasswordPayload) => {
			const { error } = await api.POST("/auth/reset-password", input)
			if (error) throw error
		},
		onSuccess: () => endSession(queryClient),
	})
}

import { useMutation } from "@tanstack/react-query"
import type { ForgotPasswordPayload } from "@web/libs/api"
import { api } from "@web/libs/api"
import { authKeys } from "./keys.ts"

export function useForgotPassword() {
	return useMutation({
		mutationKey: authKeys.forgotPassword,
		mutationFn: async (input: ForgotPasswordPayload) => {
			const { error } = await api.POST("/auth/forgot-password", input)
			if (error) throw error
		},
	})
}

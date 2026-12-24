import { useMutation, useQueryClient } from "@tanstack/react-query"
import type { RegisterPayload } from "@web/libs/api"
import { api, unwrap } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { SECRET_MUTATION_GC_MS } from "./mutation-policy.ts"
import { startSession } from "./session-state.ts"

export function useRegister() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.register,
		gcTime: SECRET_MUTATION_GC_MS,
		mutationFn: async (input: RegisterPayload) => unwrap(await api.POST("/auth/register", input)),
		onSuccess: (session) => startSession(queryClient, session),
	})
}

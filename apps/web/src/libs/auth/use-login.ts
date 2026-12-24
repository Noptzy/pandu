import { useMutation, useQueryClient } from "@tanstack/react-query"
import type { LoginPayload } from "@web/libs/api"
import { api, unwrap } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { SECRET_MUTATION_GC_MS } from "./mutation-policy.ts"
import { startSession } from "./session-state.ts"

export function useLogin() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.login,
		gcTime: SECRET_MUTATION_GC_MS,
		mutationFn: async (input: LoginPayload) => unwrap(await api.POST("/auth/login", input)),
		onSuccess: (session) => startSession(queryClient, session),
	})
}

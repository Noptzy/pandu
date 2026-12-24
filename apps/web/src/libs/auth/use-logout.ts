import { useMutation, useQueryClient } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import { ApiError, api, toUserMessage } from "@web/libs/api"
import { authKeys } from "./keys.ts"
import { endSession } from "./session-state.ts"

const UNAUTHORIZED = 401

export const LOGOUT_FAILED_TOAST_TITLE = "Belum berhasil keluar"

export function useLogout() {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: authKeys.logout,
		mutationFn: async () => {
			const { error } = await api.POST("/auth/logout")
			const alreadyOut = error instanceof ApiError && error.status === UNAUTHORIZED
			if (error && !alreadyOut) throw error
		},
		onSuccess: () => endSession(queryClient),
		onError: (error) =>
			pushToast({ kind: "danger", title: LOGOUT_FAILED_TOAST_TITLE, text: toUserMessage(error) }),
	})
}

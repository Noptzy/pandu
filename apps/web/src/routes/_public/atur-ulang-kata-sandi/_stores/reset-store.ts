import { createStore } from "@tanstack/react-store"
import { resetCooldown } from "./reset-cooldown.ts"

export const RESET_STATUS = { form: "form", rejected: "rejected", done: "done" } as const

export type ResetStatus = (typeof RESET_STATUS)[keyof typeof RESET_STATUS]

type ResetState = { token: string | null; status: ResetStatus }

const INITIAL: ResetState = { token: null, status: RESET_STATUS.form }

export const resetStore = createStore<ResetState>(INITIAL)

export function resetPasswordReset(): void {
	resetCooldown.clear()
	resetStore.setState(() => INITIAL)
}

export function openResetLink(token: string | null): void {
	resetCooldown.clear()
	resetStore.setState(() => ({ token, status: RESET_STATUS.form }))
}

export function rejectResetLink(): void {
	resetStore.setState(() => ({ token: null, status: RESET_STATUS.rejected }))
}

export function finishReset(): void {
	resetStore.setState(() => ({ token: null, status: RESET_STATUS.done }))
}

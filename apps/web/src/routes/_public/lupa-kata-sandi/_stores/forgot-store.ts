import { createStore } from "@tanstack/react-store"
import { forgotCooldown } from "./forgot-cooldown.ts"

type ForgotState = { email: string; sent: boolean }

const INITIAL: ForgotState = { email: "", sent: false }

export const forgotStore = createStore<ForgotState>(INITIAL)

export function resetForgot(): void {
	forgotCooldown.clear()
	forgotStore.setState(() => INITIAL)
}

export function markSent(email: string): void {
	forgotStore.setState(() => ({ email, sent: true }))
}

export function editForgotEmail(): void {
	forgotStore.setState((state) => ({ ...state, sent: false }))
}

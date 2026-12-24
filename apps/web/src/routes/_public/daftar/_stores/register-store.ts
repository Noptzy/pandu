import { createStore } from "@tanstack/react-store"
import { registerCooldown } from "./register-cooldown.ts"

export const REGISTER_STEP = { account: "akun", business: "usaha" } as const

export type RegisterStep = (typeof REGISTER_STEP)[keyof typeof REGISTER_STEP]

type RegisterState = { step: RegisterStep; wentBack: boolean }

const INITIAL: RegisterState = { step: REGISTER_STEP.account, wentBack: false }

export const registerStore = createStore<RegisterState>(INITIAL)

export function resetRegister(): void {
	registerCooldown.clear()
	registerStore.setState(() => INITIAL)
}

export function goToBusiness(): void {
	registerStore.setState(() => ({ step: REGISTER_STEP.business, wentBack: false }))
}

export function goToAccount(): void {
	registerStore.setState(() => ({ step: REGISTER_STEP.account, wentBack: true }))
}

import { createStore } from "@tanstack/react-store"
import type { MethodProfile } from "@web/components/features/area/method-content.ts"
import type { OrbState } from "@web/components/features/orb"

export type LandingState = {
	readonly profile: MethodProfile
	readonly areaId: number | null
	readonly draft: string
	readonly orb: OrbState
	readonly question: string | undefined
}

const INITIAL: LandingState = {
	profile: "kopi",
	areaId: null,
	draft: "",
	orb: "idle",
	question: undefined,
}

export const landingStore = createStore<LandingState>(INITIAL)

export const landingActions = {
	reset(): void {
		landingStore.setState(() => INITIAL)
	},
	setProfile(id: string): void {
		const profile: MethodProfile = id === "makan" ? "makan" : "kopi"
		landingStore.setState((state) => ({ ...state, profile }))
	},
	pickArea(areaId: number): void {
		landingStore.setState((state) => ({ ...state, areaId }))
	},
	write(draft: string): void {
		landingStore.setState((state) => ({ ...state, draft }))
	},
	setOrb(orb: OrbState): void {
		landingStore.setState((state) => ({ ...state, orb }))
	},
	ask(question: string | undefined): void {
		landingStore.setState((state) => ({ ...state, question }))
	},
}

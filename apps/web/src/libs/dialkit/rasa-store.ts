import { createStore } from "@tanstack/react-store"
import { RASA_DEFAULTS, type Rasa } from "./rasa.ts"

export const rasaStore = createStore<Rasa>(RASA_DEFAULTS)

export function setRasa(next: Rasa): void {
	rasaStore.setState(() => next)
}

export function resetRasa(): void {
	setRasa(RASA_DEFAULTS)
}

import { useSelector } from "@tanstack/react-store"
import type { Cooldown } from "./create-cooldown.ts"

export function useCooldown(cooldown: Cooldown) {
	const remaining = useSelector(cooldown.store, (state) => state.remaining)
	return { remaining, active: remaining > 0 }
}

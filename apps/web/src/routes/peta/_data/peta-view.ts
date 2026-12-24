import type { MethodProfile } from "@web/components/features/area"
import type { PetaMode } from "../_constants/modes.ts"

export function profileOf(mode: PetaMode, remembered: MethodProfile): MethodProfile {
	return mode === "sebaran" ? remembered : mode
}

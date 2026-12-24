import { AREA_PROFILE, type AreaProfile } from "@web/libs/api"
import { FNB_OPTIONS } from "../_constants/welcome-options.ts"
import type { FnbType } from "../_constants/welcome-values.ts"

export function profileOf(fnbType: FnbType | null): AreaProfile {
	return FNB_OPTIONS.find((option) => option.value === fnbType)?.profile ?? AREA_PROFILE.coffee
}

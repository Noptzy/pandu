import type { AssistantMapEffect } from "@web/components/features/assistant"
import type { DashboardSearch } from "../../peta/_schema/dashboard-search.ts"

export function toMapSearch(effect: AssistantMapEffect): DashboardSearch {
	const mode = effect.mode === "sebaran" ? undefined : (effect.mode ?? undefined)
	if (effect.compare.length > 1) return { mode, tab: "banding" }
	return { mode, area: effect.select ?? undefined }
}

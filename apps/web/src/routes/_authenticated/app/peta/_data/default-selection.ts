import type { MethodProfile } from "@web/components/features/area"
import type { AreaSummary, BusinessProfile } from "@web/libs/api"

const NOT_OPEN_YET = "baru"

export function homeProfile(business: BusinessProfile | undefined): MethodProfile {
	return business?.fnbType === "makan" ? "makan" : "kopi"
}

export function defaultAreaId(
	business: BusinessProfile | undefined,
	summaries: readonly AreaSummary[],
): number | null {
	const own = business?.stage === NOT_OPEN_YET ? null : (business?.areaId ?? null)
	if (own !== null && summaries.some((summary) => summary.id === own)) return own
	const [top] = [...summaries].sort((a, b) => a.rank - b.rank || a.id - b.id)
	return top?.id ?? null
}

import type { BusinessPayload, BusinessProfile } from "@web/libs/api"

export function toBusinessPayload(business: BusinessProfile, name: string): BusinessPayload | null {
	const { stage, fnbType, priceRange, customers } = business
	if (!stage || !fnbType || !priceRange) return null
	const areaId = business.areaId ?? null
	return { name: name.trim(), stage, areaId, fnbType, customers, priceRange }
}

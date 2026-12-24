import type { AreaSummary } from "@web/libs/api"

export type DistrictItem = { id: string; label: string }

export function toDistrictItems(areas: readonly AreaSummary[]): DistrictItem[] {
	return areas
		.map((area) => ({ id: String(area.id), label: area.name }))
		.sort((first, second) => first.label.localeCompare(second.label, "id"))
}

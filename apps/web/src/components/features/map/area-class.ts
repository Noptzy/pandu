import type { AreaClass } from "@web/components/features/map"

const LEVELS = [0, 1, 2, 3, 4] as const satisfies readonly AreaClass[]
const TOP_LEVEL = 4
const AREAS_PER_CLASS = 6

export function toAreaClass(value: number): AreaClass {
	if (!Number.isFinite(value)) return LEVELS[0]
	const index = Math.min(TOP_LEVEL, Math.max(0, Math.round(value)))
	return LEVELS[index] ?? LEVELS[0]
}

export function classOfRank(rank: number): AreaClass {
	return toAreaClass(TOP_LEVEL - Math.floor((rank - 1) / AREAS_PER_CLASS))
}

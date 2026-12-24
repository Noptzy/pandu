import type { AreaFactor, AreaFactorKey } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { AREA_CARD_COPY } from "./area-card-copy.ts"
import { CRITERION_KEYS } from "./method-content.ts"

const LEAD_VALUE = 80
const FULL = 100
const UNKNOWN_ORDER = CRITERION_KEYS.length

export type FactorView = {
	readonly key: AreaFactorKey
	readonly label: string
	readonly value: string
	readonly scale: string
	readonly isLead: boolean
	readonly detail: string
}

const ORDER = new Map<AreaFactorKey, number>(CRITERION_KEYS.map((key, index) => [key, index]))

function orderOf(key: AreaFactorKey): number {
	return ORDER.get(key) ?? UNKNOWN_ORDER
}

export function orderFactors(factors: readonly AreaFactor[]): readonly AreaFactor[] {
	return [...factors].sort((a, b) => orderOf(a.key) - orderOf(b.key))
}

export function barScale(value: number): string {
	const ratio = Number.isFinite(value) ? Math.min(1, Math.max(0, value / FULL)) : 0
	return `scaleX(${ratio.toFixed(2)})`
}

function detailOf(factor: AreaFactor): string {
	const base = `${AREA_CARD_COPY.weight} ${formatWhole(factor.weight)}`
	return factor.key === "competition" ? `${base}, ${AREA_CARD_COPY.competitionHint}` : base
}

export function toFactorViews(factors: readonly AreaFactor[]): readonly FactorView[] {
	return orderFactors(factors).map((factor) => ({
		key: factor.key,
		label: factor.label,
		value: formatWhole(factor.value),
		scale: barScale(factor.value),
		isLead: factor.value >= LEAD_VALUE,
		detail: detailOf(factor),
	}))
}

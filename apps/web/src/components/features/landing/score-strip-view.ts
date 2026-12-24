import { type FactorView, toFactorViews } from "@web/components/features/area"
import type { AreaDetail, AreaFactor, AreaSummary } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { lowerFirst } from "@web/utils/text-case.ts"

export type ScoreStripView = {
	readonly score: string
	readonly name: string
	readonly text: string
	readonly factors: readonly FactorView[]
}

export const FIRST_AREA = "Coblong"

export const STRIP_COPY = {
	loading: "Memuat skor kecamatan",
	failed: "Skor belum bisa dimuat",
	retry: "Buka peta untuk mencoba lagi.",
	empty: "–",
} as const

export function firstAreaId(areas: readonly AreaSummary[]): number | null {
	return (areas.find((area) => area.name === FIRST_AREA) ?? areas[0])?.id ?? null
}

function extremes(factors: readonly AreaFactor[]): string {
	const sorted = [...factors].sort((a, b) => b.value - a.value)
	const best = sorted[0]
	const worst = sorted.at(-1)
	if (!best || !worst || best === worst) return ""
	return ` Paling kuat di ${lowerFirst(best.label)}, paling lemah di ${lowerFirst(worst.label)}.`
}

export function toScoreStrip(detail: AreaDetail, total: number): ScoreStripView {
	return {
		score: formatWhole(detail.score),
		name: detail.name,
		text: `Dari 100, peringkat ${detail.rank} dari ${total}.${extremes(detail.factors)}`,
		factors: toFactorViews(detail.factors),
	}
}

export function waitingStrip(hasFailed: boolean): ScoreStripView {
	return {
		score: STRIP_COPY.empty,
		name: hasFailed ? STRIP_COPY.failed : STRIP_COPY.loading,
		text: hasFailed ? STRIP_COPY.retry : "",
		factors: [],
	}
}

import {
	type AssistantPoint,
	CRITERIA,
	CRITERION_KEYS,
	type CriterionKey,
	DEFAULT_WEIGHTS,
	METHOD_COPY,
	METHOD_FACTS,
	type MethodFact,
	type MethodProfile,
	PROFILE_LABELS,
	VERDICT_TIERS,
	type VerdictTier,
	WEIGHT_BAR_MAX,
} from "@web/components/features/area"
import type { ScoreRamp } from "@web/components/ui"
import { type FaqItem, METHOD_FAQ } from "../_constants/faq.ts"

export type MethodWeightRow = {
	readonly key: CriterionKey
	readonly name: string
	readonly hint: string
	readonly value: number
	readonly barWidth: string
}

export type MethodTierRow = {
	readonly id: string
	readonly ramp: ScoreRamp
	readonly text: string
}

export type MethodView = {
	readonly title: string
	readonly lead: string
	readonly weightsTitle: string
	readonly weightsTotal: string
	readonly weights: readonly MethodWeightRow[]
	readonly tiers: readonly MethodTierRow[]
	readonly rankingNote: string
	readonly assistantTitle: string
	readonly assistantPoints: readonly AssistantPoint[]
	readonly dataTitle: string
	readonly facts: readonly MethodFact[]
	readonly faq: readonly FaqItem[]
	readonly attribution: string
}

function tierText(tier: VerdictTier, index: number): string {
	const isLast = index === VERDICT_TIERS.length - 1
	const above = VERDICT_TIERS[index - 1]
	if (isLast && above) return `di bawah ${above.minScore}: ${tier.label}`
	return `${tier.minScore} ke atas: ${tier.label}`
}

export function useMethodDrawer(profile: MethodProfile): MethodView {
	const weights = DEFAULT_WEIGHTS[profile]
	const total = CRITERION_KEYS.reduce((sum, key) => sum + weights[key], 0)

	return {
		title: METHOD_COPY.title,
		lead: METHOD_COPY.lead,
		weightsTitle: `Bobot bawaan ${PROFILE_LABELS[profile]}`,
		weightsTotal: `Total ${total}`,
		weights: CRITERION_KEYS.map((key) => ({
			key,
			name: CRITERIA[key].name,
			hint: CRITERIA[key].hint,
			value: weights[key],
			barWidth: `${(weights[key] * 100) / WEIGHT_BAR_MAX}%`,
		})),
		tiers: VERDICT_TIERS.map((tier, index) => ({
			id: tier.id,
			ramp: tier.ramp,
			text: tierText(tier, index),
		})),
		rankingNote: METHOD_COPY.rankingNote,
		assistantTitle: METHOD_COPY.assistantTitle,
		assistantPoints: METHOD_COPY.assistantPoints,
		dataTitle: METHOD_COPY.dataTitle,
		facts: METHOD_FACTS,
		faq: METHOD_FAQ,
		attribution: METHOD_COPY.attribution,
	}
}

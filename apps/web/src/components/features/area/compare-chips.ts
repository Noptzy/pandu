import { COMPARE_LETTERS } from "@web/components/features/map"
import type { AreaSummary } from "@web/libs/api"
import { COMPARE_COPY } from "./compare-copy.ts"
import { removeFocusTarget } from "./focus-target.ts"

export type CompareChip = {
	readonly id: number
	readonly letter: string
	readonly name: string
	readonly removeLabel: string
	readonly removeTarget: string
}

export function letterAt(index: number): string {
	return COMPARE_LETTERS[index] ?? String(index + 1)
}

export function toCompareChips(
	ids: readonly number[],
	summaries: readonly AreaSummary[],
): readonly CompareChip[] {
	return ids.map((id, index) => {
		const name = summaries.find((summary) => summary.id === id)?.name ?? `Kecamatan ${id}`
		return {
			id,
			letter: letterAt(index),
			name,
			removeLabel: `${COMPARE_COPY.remove} ${name}`,
			removeTarget: removeFocusTarget(id),
		}
	})
}

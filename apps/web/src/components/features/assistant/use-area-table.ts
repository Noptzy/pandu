import { useSuspenseQuery } from "@tanstack/react-query"
import { areaCompareQueryOptions } from "@web/libs/api"
import { type AnswerMode, MODE_PROFILE } from "./answer-profile.ts"
import { toAreaTableRows } from "./area-table-rows.ts"

export function useAreaTable(ids: readonly number[], mode: AnswerMode) {
	const comparison = useSuspenseQuery(areaCompareQueryOptions(ids, MODE_PROFILE[mode])).data
	return { rows: toAreaTableRows(comparison, mode) }
}

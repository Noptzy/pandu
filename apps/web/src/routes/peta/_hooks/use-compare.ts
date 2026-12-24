import { keepPreviousData, useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	CARD_STATE,
	type CardProblemView,
	type CardState,
	COMPARE_COPY,
	type CompareView,
	compareHeading,
	FOCUS_TARGET,
	focusNow,
	focusSoon,
	MIN_COMPARE,
	neighborOf,
	removeFocusTarget,
	toCardProblem,
	toCardState,
	toCompareView,
	toNoticeProblem,
} from "@web/components/features/area"
import { areaCompareQueryOptions } from "@web/libs/api"
import { PROFILE_AREA } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { ACCOUNT_PROMPT, accountPromptActions } from "../_stores/account-prompt-store.ts"
import { mapActions, mapSelectors, mapStore } from "../_stores/map-store.ts"
import { useMapSelection } from "./use-map-selection.ts"
import { usePetaView } from "./use-peta-view.ts"

const ACTIONS = {
	title: COMPARE_COPY.problemTitle,
	resetLabel: COMPARE_COPY.reset,
	reset: mapActions.clearCompare,
}

function problemOf(
	state: CardState,
	view: CompareView | null,
	failure: () => CardProblemView,
): CardProblemView | null {
	if (state === CARD_STATE.error) return failure()
	if (view && view.columns.length === 0) return toNoticeProblem(ACTIONS, COMPARE_COPY.noColumns)
	return null
}

export function useCompare() {
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const { profile } = usePetaView()
	const selection = useMapSelection()
	const query = useQuery({
		...areaCompareQueryOptions(compareIds, PROFILE_AREA[profile]),
		enabled: compareIds.length >= MIN_COMPARE,
		placeholderData: keepPreviousData,
	})
	const state = toCardState(query)
	const retry = () => {
		void query.refetch()
	}
	const view = query.data
		? toCompareView(query.data, compareIds, profile, !query.isPlaceholderData)
		: null
	const hasColumns = view !== null && view.columns.length > 0
	const problem = problemOf(state, view, () =>
		toCardProblem({
			...ACTIONS,
			error: query.error,
			missing: COMPARE_COPY.missing,
			retryLabel: COMPARE_COPY.retry,
			retry,
		}),
	)

	return {
		heading: compareHeading(compareIds.length, profile),
		isLoading: state === CARD_STATE.loading,
		view: hasColumns ? view : null,
		problem,
		loadingLabel: COMPARE_COPY.loading,
		tableLabel: COMPARE_COPY.tableLabel,
		closeLabel: COMPARE_COPY.closeLabel,
		saveLabel: COMPARE_COPY.save,
		explainLabel: PETA_COPY.explain,
		profile,
		names: hasColumns ? view.columns.map((column) => column.name) : [],
		winnerLabel: COMPARE_COPY.winner,
		factorColumn: COMPARE_COPY.factorColumn,
		remove: (areaId: number) => {
			const next = neighborOf(compareIds, areaId)
			const stays = compareIds.length > MIN_COMPARE
			if (stays && next !== null) focusNow(removeFocusTarget(next))
			mapActions.toggleCompare(areaId)
			if (!stays) focusSoon(FOCUS_TARGET.compareBar)
		},
		close: selection.closePanel,
		save: () => accountPromptActions.open(ACCOUNT_PROMPT.compare),
	}
}

import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import {
	AREA_CARD_COPY,
	CARD_STATE,
	COMPARE_COPY,
	cleanNotes,
	toCardProblem,
	toCardState,
	toFactorViews,
} from "@web/components/features/area"
import { pushToast } from "@web/components/ui"
import {
	ApiError,
	areaDetailQueryOptions,
	toUserMessage,
	watchlistQueryOptions,
} from "@web/libs/api"
import { PROFILE_AREA } from "@web/routes/peta/_constants/modes.ts"
import { PETA_COPY } from "@web/routes/peta/_constants/peta-copy.ts"
import { mapActions, mapSelectors, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { useSaveWatchlist } from "../_apis/watchlist.ts"
import { DETAIL_COPY } from "../_constants/dashboard-copy.ts"
import { toDetailHeader, toDetailSentence } from "../_data/detail-view.ts"
import { isSaved } from "../_data/watchlist-view.ts"
import { useDashboardView } from "./use-dashboard-view.ts"

const CONFLICT = 409

function reportSaveFailure(error: unknown): void {
	if (error instanceof ApiError && error.status === CONFLICT) {
		pushToast({ kind: "info", title: DETAIL_COPY.alreadyTitle, text: DETAIL_COPY.alreadyText })
		return
	}
	pushToast({ kind: "danger", title: DETAIL_COPY.saveFailedTitle, text: toUserMessage(error) })
}

export function useDetailTab() {
	const view = useDashboardView()
	const { areaId, mode, summaries } = view
	const summary = summaries.find((item) => item.id === areaId)
	const query = useQuery({
		...areaDetailQueryOptions(areaId ?? 0, PROFILE_AREA[mode]),
		enabled: summary !== undefined,
	})
	const saved = useQuery(watchlistQueryOptions()).data ?? []
	const compareIds = useSelector(mapStore, mapSelectors.compareIds)
	const save = useSaveWatchlist({
		onSaved: (item) =>
			pushToast({ kind: "success", title: `${item.areaName} ${DETAIL_COPY.savedToast}` }),
		onFailed: reportSaveFailure,
	})
	const state = toCardState(query)
	const detail = query.data
	const isCompared = summary !== undefined && compareIds.includes(summary.id)
	const alreadySaved = summary !== undefined && isSaved(saved, summary.id, mode)

	return {
		isDeciding: view.isDeciding,
		isEmpty: !view.isDeciding && areaId === null,
		missing:
			areaId !== null && !summary
				? {
						title: PETA_COPY.missingAreaTitle,
						hint: PETA_COPY.missingAreaHint,
						actionLabel: PETA_COPY.missingAreaClose,
						onAction: view.clearArea,
					}
				: null,
		header: summary ? toDetailHeader(summary, summaries.length, mode) : null,
		isLoading: summary !== undefined && state === CARD_STATE.loading,
		problem:
			summary && state === CARD_STATE.error
				? toCardProblem({
						error: query.error,
						missing: AREA_CARD_COPY.missing,
						title: AREA_CARD_COPY.problemTitle,
						retryLabel: AREA_CARD_COPY.retry,
						retry: () => void query.refetch(),
					})
				: null,
		body: detail
			? {
					sentence: toDetailSentence(detail),
					factors: toFactorViews(detail.factors),
					reasons: cleanNotes(detail.reasons, "reason"),
					risks: cleanNotes(detail.risks, "risk"),
				}
			: null,
		compare: {
			label: isCompared ? DETAIL_COPY.compared : DETAIL_COPY.compare,
			icon: isCompared ? ("check" as const) : ("cols" as const),
			pressed: isCompared,
			toggle: () => {
				if (summary && mapActions.toggleCompare(summary.id) === "full") {
					pushToast({ kind: "info", title: COMPARE_COPY.fullTitle, text: COMPARE_COPY.fullHint })
				}
			},
		},
		save: {
			label: alreadySaved ? DETAIL_COPY.saved : DETAIL_COPY.save,
			icon: alreadySaved ? ("check" as const) : ("bookmark" as const),
			disabled: alreadySaved,
			pending: save.isPending,
			press: () => {
				if (!summary || alreadySaved || save.isPending) return
				save.mutate({
					areaId: summary.id,
					areaName: summary.name,
					profile: mode,
					note: DETAIL_COPY.saveNote,
				})
			},
		},
	}
}

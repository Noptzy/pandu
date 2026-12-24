import { useSelector } from "@tanstack/react-store"
import { focusSoon } from "@web/components/features/area"
import { pushToast } from "@web/components/ui"
import { ApiError, toUserMessage } from "@web/libs/api"
import { useRemoveWatchlist } from "../_apis/watchlist.ts"
import { WATCHLIST_COPY, WATCHLIST_FOCUS } from "../_constants/dashboard-copy.ts"
import { dashboardActions, dashboardStore } from "../_stores/dashboard-store.ts"

const NOT_FOUND = 404

function finish(title: string, kind: "success" | "info"): void {
	dashboardActions.dismissRemoval()
	pushToast({ kind, title })
	focusSoon(WATCHLIST_FOCUS)
}

export function useRemoveDialog() {
	const target = useSelector(dashboardStore, (state) => state.removal)
	const remove = useRemoveWatchlist({
		onRemoved: (input) => finish(`${input.areaName} ${WATCHLIST_COPY.removedToast}`, "success"),
		onFailed: (error, input) => {
			if (error instanceof ApiError && error.status === NOT_FOUND) {
				finish(`${input.areaName} ${WATCHLIST_COPY.goneToast}`, "info")
				return
			}
			pushToast({
				kind: "danger",
				title: WATCHLIST_COPY.removeFailedTitle,
				text: toUserMessage(error),
			})
		},
	})

	return {
		isOpen: target !== null,
		title: target
			? `${WATCHLIST_COPY.remove} ${target.areaName} ${WATCHLIST_COPY.removeSuffix}?`
			: "",
		isPending: remove.isPending,
		onOpenChange: (open: boolean) => {
			if (!open && !remove.isPending) dashboardActions.dismissRemoval()
		},
		cancel: dashboardActions.dismissRemoval,
		confirm: () => {
			if (target && !remove.isPending) remove.mutate(target)
		},
	}
}

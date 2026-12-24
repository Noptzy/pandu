import { useSelector } from "@tanstack/react-store"
import { RESET_PROBLEMS, type ResetProblem } from "../_constants/reset-copy.ts"
import { RESET_STATUS, type ResetStatus, resetStore } from "../_stores/reset-store.ts"

function problemOf(status: ResetStatus, hasToken: boolean): ResetProblem | null {
	if (status === RESET_STATUS.rejected) return RESET_PROBLEMS.rejected
	if (status === RESET_STATUS.form && !hasToken) return RESET_PROBLEMS.missing
	return null
}

export function useResetPage() {
	const status = useSelector(resetStore, (state) => state.status)
	const hasToken = useSelector(resetStore, (state) => state.token !== null)
	return {
		showForm: status === RESET_STATUS.form && hasToken,
		showDone: status === RESET_STATUS.done,
		problem: problemOf(status, hasToken),
	}
}

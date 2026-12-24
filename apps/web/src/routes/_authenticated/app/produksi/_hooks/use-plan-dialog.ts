import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { priorityQueryOptions } from "../_apis/production.ts"
import { toPlanDialog } from "../_data/plan-dialog-view.ts"
import { planDialogStore, setPlanDialog } from "../_stores/plan-dialog-store.ts"
import { useTakePlan } from "./use-take-plan.ts"

export function usePlanDialog() {
	const priority = useQuery(priorityQueryOptions())
	const isOpen = useSelector(planDialogStore, (state) => state.isOpen)
	const plan = useTakePlan(() => setPlanDialog(false))
	return {
		...plan,
		isOpen: isOpen && priority.data !== undefined,
		view: priority.data ? toPlanDialog(priority.data) : null,
		open: () => setPlanDialog(true),
		setOpen: (next: boolean) => {
			if (!plan.isSending) setPlanDialog(next)
		},
	}
}

export type PlanDialogModel = ReturnType<typeof usePlanDialog>
